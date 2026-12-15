"""Writes the Mandarin word readings that voigic needs: for each word of jieba's dictionary,
pypinyin's reading of the whole word when it differs from the reading of its characters one by
one. Run it with misaki's dependencies (jieba, pypinyin) installed:

    python tools/make_mandarin_readings.py libs/core/src/features/mandarin_phonemes/word_readings.tsv
"""
import os
import sys

import jieba
from pypinyin import Style, lazy_pinyin


def reading(text):
    return lazy_pinyin(text, style=Style.TONE3, neutral_tone_with_five=True)


def main(out_path):
    dict_path = os.path.join(os.path.dirname(jieba.__file__), 'dict.txt')
    rows = []
    with open(dict_path, encoding='utf-8') as words:
        for line in words:
            word = line.split(' ', 1)[0]
            if len(word) < 2 or not all('\u4e00' <= c <= '\u9fff' for c in word):
                continue
            whole = reading(word)
            alone = [reading(c)[0] for c in word]
            if whole != alone and len(whole) == len(word):
                rows.append(f"{word}\t{' '.join(whole)}")
    with open(out_path, 'w', encoding='utf-8', newline='\n') as out:
        out.write('\n'.join(sorted(rows)) + '\n')
    print(len(rows), 'words')


if __name__ == '__main__':
    main(sys.argv[1])
