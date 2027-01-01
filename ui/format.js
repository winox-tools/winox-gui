export const number = new Intl.NumberFormat('ru-RU', {
  maximumFractionDigits: 1,
});

const units = ['Б', 'КиБ', 'МиБ', 'ГиБ', 'ТиБ', 'ПиБ'];

export function bytes(value) {
  if (value == null) return '—';

  const exponent = Math.floor(Math.log(Math.max(1, value)) / Math.log(1024));
  const unit = Math.min(units.length - 1, exponent);
  return number.format(value / 1024 ** unit) + ' ' + units[unit];
}

export function basename(path) {
  return path.split('\\').filter(Boolean).at(-1) ?? path;
}
