import { formatClock } from '@/features/context/formatTokens';

const BYTES_PER_KB = 1024;
const BYTES_PER_MB = 1024 * 1024;

const ONE_DECIMAL = new Intl.NumberFormat('de-DE', {
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});
const FULL_DATE = new Intl.DateTimeFormat('de-DE', {
  day: '2-digit',
  month: '2-digit',
  year: 'numeric',
});

/** „812 B“, „1,2 KB“, „1,5 MB“. */
export function librarySizeText(bytes: number): string {
  if (bytes < BYTES_PER_KB) {
    return `${String(bytes)} B`;
  }
  if (bytes < BYTES_PER_MB) {
    return `${ONE_DECIMAL.format(bytes / BYTES_PER_KB)} KB`;
  }
  return `${ONE_DECIMAL.format(bytes / BYTES_PER_MB)} MB`;
}

/** „heute 14:19“, „gestern“ oder das Datum — nach Kalendertagen. */
export function changedText(milliseconds: number, now: Date): string {
  const day: string = new Date(milliseconds).toDateString();
  if (day === now.toDateString()) {
    return `heute ${formatClock(milliseconds)}`;
  }
  const yesterday = new Date(now);
  yesterday.setDate(yesterday.getDate() - 1);
  if (day === yesterday.toDateString()) {
    return 'gestern';
  }
  return FULL_DATE.format(milliseconds);
}
