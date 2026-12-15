/** The words of the Japanese dictionary notice. */
export const JAPANESE_DICTIONARY_CONTENT = {
  needed:     (megabytes: number) => `Japanese needs a dictionary of words and their readings (UniDic, ${megabytes} MB to download). voigic installs it in your own folder.`,
  install:    'Install the dictionary',
  installing: 'Installing the dictionary…',
  failed:     'voigic could not install the dictionary',
} as const
