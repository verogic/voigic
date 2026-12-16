"""Makes the Parler-TTS model files that voigic downloads, from parler-tts-mini-v1.

The model is exported to ONNX in parts that voigic runs itself: the text encoder, the prompt
embedding, the decoder (one graph for the first step, one for the next steps, both with a batch
and padding masks) and the DAC audio decoder. The weights are stored in float16 to halve the
download, but every calculation stays in float32: float16 calculation makes the speech rough.
The two decoder graphs share one weight file.

voigic does not download these weight files. It ships the graphs with weights-map.json, which says
where each weight comes from in the official model.safetensors (a plain copy, a transposed copy,
or a DAC weight-norm pair), and builds the weight files on the user's computer. Copy the .onnx
files and weights-map.json to libs/core/assets/parler-mini-1/.

Run it with parler-tts (and torch, onnx) installed, and the model files in a folder:

    python tools/make_parler_model.py <model folder> <output folder>
    python tools/make_parler_model.py --map-only <model folder> <output folder>
    python tools/make_parler_model.py --pin <weights-map.json> <folder that voigic built>

After `voigic install parler-tts` has built the weight files from the map, --pin writes the sha256
of each built file into the map, so that voigic checks every later build against it.

The model folder holds config.json, tokenizer.json and model.safetensors of
parler-tts/parler-tts-mini-v1 at revision 0392b9451a601e528fd863bbb0598431fee810d9.
"""
import hashlib
import json
import os
import shutil
import sys

import numpy as np
import onnx
import torch
from onnx import TensorProto, helper, numpy_helper
from parler_tts import ParlerTTSForConditionalGeneration

LAYERS = 24
HIDDEN = 1024
CODEBOOKS = 9
OPSET = 17
KV = [f"{name}{layer}" for layer in range(LAYERS) for name in ("k", "v", "ck", "cv")]


def flat(cache):
    return [tensor for layer in cache for tensor in layer]


def load(model_dir):
    torch.set_grad_enabled(False)
    model = ParlerTTSForConditionalGeneration.from_pretrained(model_dir, attn_implementation="eager").eval()
    model.requires_grad_(False)
    return model


def wrappers(model):
    decoder = model.decoder

    class TextEncoder(torch.nn.Module):
        def forward(self, ids, mask):
            hidden = model.text_encoder(input_ids=ids, attention_mask=mask).last_hidden_state
            projection = getattr(model, "enc_to_dec_proj", None)
            return projection(hidden) if projection is not None else hidden

    class PromptEmbed(torch.nn.Module):
        def forward(self, ids):
            return model.embed_prompts(ids)

    class DecoderStart(torch.nn.Module):
        def forward(self, codes, prompt, enc, enc_mask, mask):
            out = decoder(input_ids=codes, encoder_hidden_states=enc, encoder_attention_mask=enc_mask,
                          prompt_hidden_states=prompt, attention_mask=mask, use_cache=True, return_dict=True)
            return (out.logits[:, -1:], *flat(out.past_key_values))

    class DecoderStep(torch.nn.Module):
        def forward(self, codes, enc, enc_mask, mask, *past):
            cache = tuple(tuple(past[i * 4:(i + 1) * 4]) for i in range(LAYERS))
            out = decoder(input_ids=codes, encoder_hidden_states=enc, encoder_attention_mask=enc_mask,
                          attention_mask=mask, past_key_values=cache, use_cache=True, return_dict=True)
            return (out.logits, *flat(out.past_key_values))

    class AudioDecoder(torch.nn.Module):
        def forward(self, codes):
            return model.audio_encoder.decode(audio_codes=codes, audio_scales=[None]).audio_values

    return TextEncoder(), PromptEmbed(), DecoderStart(), DecoderStep(), AudioDecoder()


def export_all(model, folder):
    text_encoder, prompt_embed, start, step, audio = wrappers(model)
    batch, prompt_len, enc_len = 2, 5, 7
    ids = torch.tensor([[100, 200, 300, 400, 500, 600, 1], [100, 200, 300, 1, 0, 0, 0]])
    enc_mask = torch.tensor([[1] * 7, [1, 1, 1, 1, 0, 0, 0]])
    codes = torch.full((batch * CODEBOOKS, 1), 1025)
    prompt = torch.randn(batch, prompt_len, HIDDEN)
    enc = torch.randn(batch, enc_len, HIDDEN)
    mask = torch.ones(batch, prompt_len + 1, dtype=torch.long)
    mask[1, :2] = 0
    kv_axes = {n: ({0: "batch", 2: "past"} if n[0] in "kv" else {0: "batch", 2: "enc"}) for n in KV}
    out_axes = {f"o_{n}": ({0: "batch", 2: "next"} if n[0] in "kv" else a) for n, a in kv_axes.items()}

    def export(module, args, name, inputs, outputs, axes):
        os.makedirs(f"{folder}/{name}", exist_ok=True)
        torch.onnx.export(module, args, f"{folder}/{name}/{name}.onnx", input_names=inputs, output_names=outputs,
                          dynamic_axes=axes, opset_version=OPSET, dynamo=False)
        print("exported", name, flush=True)

    export(text_encoder, (ids, enc_mask), "text_encoder", ["ids", "mask"], ["hidden"],
           {"ids": {0: "batch", 1: "t"}, "mask": {0: "batch", 1: "t"}, "hidden": {0: "batch", 1: "t"}})
    export(prompt_embed, (ids,), "prompt_embed", ["ids"], ["embeds"],
           {"ids": {0: "batch", 1: "t"}, "embeds": {0: "batch", 1: "t"}})
    first = start(codes, prompt, enc, enc_mask, mask)
    export(start, (codes, prompt, enc, enc_mask, mask), "decoder_start",
           ["codes", "prompt", "enc", "enc_mask", "mask"], ["logits", *[f"o_{n}" for n in KV]],
           {"codes": {0: "rows"}, "prompt": {0: "batch", 1: "p"}, "enc": {0: "batch", 1: "enc"},
            "enc_mask": {0: "batch", 1: "enc"}, "mask": {0: "batch", 1: "p1"}, "logits": {0: "rows"},
            **{f"o_{n}": a for n, a in kv_axes.items()}})
    longer = torch.cat([mask, torch.ones(batch, 1, dtype=torch.long)], dim=1)
    export(step, (codes, enc, enc_mask, longer, *first[1:]), "decoder_step",
           ["codes", "enc", "enc_mask", "mask", *KV], ["logits", *[f"o_{n}" for n in KV]],
           {"codes": {0: "rows"}, "enc": {0: "batch", 1: "enc"}, "enc_mask": {0: "batch", 1: "enc"},
            "mask": {0: "batch", 1: "m"}, "logits": {0: "rows"}, **kv_axes, **out_axes})
    export(audio, (torch.randint(0, 1024, (1, 1, CODEBOOKS, 20)),), "dac", ["codes"], ["audio"],
           {"codes": {3: "frames"}, "audio": {2: "samples"}})


def half_initializers(graph):
    """Moves large float32 constants into float16 initializers, each with a Cast back to float32."""
    initializers, casts, nodes = [], [], []

    def store(name, array):
        half = numpy_helper.from_array(array.astype(np.float16), name + "__half")
        initializers.append(half)
        casts.append(helper.make_node("Cast", [half.name], [name], to=TensorProto.FLOAT))

    for init in graph.initializer:
        array = numpy_helper.to_array(init)
        if init.data_type == TensorProto.FLOAT and array.size >= 1024:
            store(init.name, array)
        else:
            initializers.append(init)
    for node in graph.node:
        value = next((a for a in node.attribute if a.name == "value"), None) if node.op_type == "Constant" else None
        if value is not None and value.t.data_type == TensorProto.FLOAT and np.prod(value.t.dims) >= 1024:
            store(node.output[0], numpy_helper.to_array(value.t))
        else:
            nodes.append(node)
    del graph.initializer[:]
    graph.initializer.extend(initializers)
    del graph.node[:]
    graph.node.extend(casts + nodes)


def write_external(models, data_name, folder):
    """Writes the large initializers of the models into one data file. A tensor that two models
    hold with the same bytes is written once, so the two decoder graphs share their weights."""
    offsets, digest_of = {}, {}
    with open(f"{folder}/{data_name}", "wb") as data:
        for model in models:
            for init in model.graph.initializer:
                raw = numpy_helper.to_array(init).tobytes()
                if len(raw) < 4096:
                    continue
                digest = hashlib.sha256(raw).hexdigest()
                if digest not in offsets:
                    data.seek(0, 2)
                    padding = (-data.tell()) % 4096
                    data.write(b"\0" * padding)
                    offsets[digest] = (data.tell(), len(raw))
                    data.write(raw)
                offset, length = offsets[digest]
                init.ClearField("raw_data")
                for field in ("float_data", "int32_data", "int64_data", "double_data"):
                    init.ClearField(field)
                init.data_location = TensorProto.EXTERNAL
                del init.external_data[:]
                for key, value in (("location", data_name), ("offset", str(offset)), ("length", str(length))):
                    entry = init.external_data.add()
                    entry.key, entry.value = key, value


def finish(raw, out):
    os.makedirs(out, exist_ok=True)
    groups = {"text_encoder": ["text_encoder"], "prompt_embed": ["prompt_embed"],
              "decoder": ["decoder_start", "decoder_step"], "dac": ["dac"]}
    for data_name, names in groups.items():
        models = []
        for name in names:
            model = onnx.load(f"{raw}/{name}/{name}.onnx")
            half_initializers(model.graph)
            models.append(model)
        write_external(models, f"{data_name}.weights", out)
        for name, model in zip(names, models):
            onnx.save(model, f"{out}/{name}.onnx")
        print("wrote", data_name, flush=True)


def manifest(out):
    files = {}
    for name in sorted(os.listdir(out)):
        with open(f"{out}/{name}", "rb") as file:
            files[name] = {"sha256": hashlib.file_digest(file, "sha256").hexdigest(), "sizeBytes": os.path.getsize(f"{out}/{name}")}
    with open(f"{out}/manifest.json", "w", encoding="utf-8", newline="\n") as file:
        json.dump(files, file, indent=2)
    print(json.dumps(files, indent=2))


def write_weights_map(model_dir, out):
    """Finds the source of every external weight in the official model.safetensors and writes
    weights-map.json. A weight is a plain copy, a transposed copy (a linear layer exported as
    MatMul), or a DAC weight-norm pair (g * v / ||v||, the norm over all axes but the first). Every
    weight must have a source, so voigic can build the weight files from the official file alone."""
    from safetensors import safe_open

    hf_path = f"{model_dir}/model.safetensors"
    source = safe_open(hf_path, "np")
    exact, norms = {}, {}

    def key(array):
        return array.dtype.str, array.shape, hashlib.sha256(np.ascontiguousarray(array).tobytes()).hexdigest()

    for name in source.keys():
        tensor = source.get_tensor(name)
        if name.endswith(".weight_g"):
            continue
        if name.endswith(".weight_v"):
            prefix = name[: -len(".weight_v")]
            v = tensor.astype(np.float64)
            g = source.get_tensor(prefix + ".weight_g").astype(np.float64)
            norm = np.sqrt((v ** 2).reshape(v.shape[0], -1).sum(1)).reshape((-1,) + (1,) * (v.ndim - 1))
            norms.setdefault(v.shape, []).append((prefix, (g * v / norm).astype(np.float32)))
            continue
        for transform, array in [("none", tensor)] + ([("transpose", tensor.T)] if tensor.ndim == 2 else []):
            for dtype in (np.float32, np.float16):
                exact.setdefault(key(array.astype(dtype)), (name, transform))

    files = {}
    for graph in ["text_encoder", "prompt_embed", "decoder_start", "decoder_step", "dac"]:
        model = onnx.load(f"{out}/{graph}.onnx", load_external_data=False)
        for init in model.graph.initializer:
            info = {entry.key: entry.value for entry in init.external_data}
            if "location" not in info:
                continue
            dtype = np.float16 if init.data_type == TensorProto.FLOAT16 else np.float32
            with open(f"{out}/{info['location']}", "rb") as data:
                data.seek(int(info["offset"]))
                raw = data.read(int(info["length"]))
            array = np.frombuffer(raw, dtype).reshape(tuple(init.dims))
            found = exact.get(key(array))
            if found is None:
                for prefix, weight in norms.get(array.shape, []):
                    if np.max(np.abs(weight.astype(dtype).astype(np.float32) - array.astype(np.float32))) <= 2e-3 * max(1.0, float(np.abs(weight).max())):
                        found = (prefix, "weight_norm")
                        break
            if found is None:
                raise SystemExit(f"{graph}: {init.name} has no source in model.safetensors")
            tensors = files.setdefault(info["location"], {})
            tensors[int(info["offset"])] = {
                "offset": int(info["offset"]),
                "dtype": "f16" if dtype is np.float16 else "f32",
                "shape": list(init.dims),
                "source": found[0],
                "transform": found[1],
            }
    with open(hf_path, "rb") as file:
        hf_sha = hashlib.file_digest(file, "sha256").hexdigest()
    weights_map = {
        "format": "voigic.parler-weights/1",
        "source": {"repository": "parler-tts/parler-tts-mini-v1", "file": "model.safetensors", "sha256": hf_sha},
        "files": [
            {"name": name, "sizeBytes": os.path.getsize(f"{out}/{name}"), "tensors": [tensors[o] for o in sorted(tensors)]}
            for name, tensors in sorted(files.items())
        ],
    }
    with open(f"{out}/weights-map.json", "w", encoding="utf-8", newline="\n") as file:
        json.dump(weights_map, file, indent=1)
    print("wrote weights-map.json:", sum(len(f["tensors"]) for f in weights_map["files"]), "tensors")


def main(model_dir, out):
    raw = f"{out}.raw"
    if not os.path.isdir(raw):
        export_all(load(model_dir), raw)
    finish(raw, out)
    shutil.copy(f"{model_dir}/tokenizer.json", f"{out}/tokenizer.json")
    shutil.rmtree(raw)
    manifest(out)
    write_weights_map(model_dir, out)


def pin(map_path, built):
    """Writes the sha256 of each weight file that voigic built into the weights map."""
    with open(map_path, encoding="utf-8") as file:
        weights_map = json.load(file)
    with open(f"{built}/manifest.json", encoding="utf-8") as file:
        manifest_files = json.load(file)
    for entry in weights_map["files"]:
        entry["sha256"] = manifest_files[entry["name"]]["sha256"]
    with open(map_path, "w", encoding="utf-8", newline="\n") as file:
        json.dump(weights_map, file, indent=1)
    print("pinned", [entry["name"] for entry in weights_map["files"]])


if __name__ == "__main__":
    if sys.argv[1] == "--pin":
        pin(sys.argv[2], sys.argv[3])
    elif sys.argv[1] == "--map-only":
        write_weights_map(sys.argv[2], sys.argv[3])
    else:
        main(sys.argv[1], sys.argv[2])
