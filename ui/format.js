import { getLanguage } from './i18n.svelte.js';

const numberFormats = {
  ru: new Intl.NumberFormat('ru', { maximumFractionDigits: 1 }),
  en: new Intl.NumberFormat('en', { maximumFractionDigits: 1 }),
};
const units = {
  ru: ['Б', 'КиБ', 'МиБ', 'ГиБ', 'ТиБ', 'ПиБ'],
  en: ['B', 'KiB', 'MiB', 'GiB', 'TiB', 'PiB'],
};

export const number = {
  format(value) {
    return numberFormats[getLanguage()].format(value);
  },
};

export function bytes(value) {
  if (value == null) return '—';

  const labels = units[getLanguage()];
  const exponent = Math.floor(Math.log(Math.max(1, value)) / Math.log(1024));
  const unit = Math.min(labels.length - 1, exponent);
  return number.format(value / 1024 ** unit) + ' ' + labels[unit];
}

export function basename(path) {
  return path.split('\\').filter(Boolean).at(-1) ?? path;
}

export function percent(part, total) {
  return total > 0 ? number.format(part / total * 100) + '%' : '—';
}
