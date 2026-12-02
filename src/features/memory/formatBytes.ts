const BYTES_PER_MEGABYTE = 1024 ** 2;
const MEGABYTES_PER_GIGABYTE = 1024;
const MEGABYTE_LIMIT = 1000;
const GIGABYTE_FORMAT = new Intl.NumberFormat('de-DE', {
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});

/** Speichergröße: unter 1 000 MB in ganzen MB, sonst in GB mit einer Nachkommastelle und
 *  deutschem Komma, z. B. `640 MB`, `1,4 GB`. */
export function formatBytes(bytes: number): string {
  const megabytes: number = bytes / BYTES_PER_MEGABYTE;
  if (megabytes >= MEGABYTE_LIMIT) {
    return `${GIGABYTE_FORMAT.format(megabytes / MEGABYTES_PER_GIGABYTE)} GB`;
  }
  return `${String(Math.round(megabytes))} MB`;
}

/** Wie `formatBytes`, aber immer in GB (für Gesamtwerte und Grenzen). */
export function formatGigabytesFixed(bytes: number): string {
  return `${GIGABYTE_FORMAT.format(bytes / BYTES_PER_MEGABYTE / MEGABYTES_PER_GIGABYTE)} GB`;
}
