import { createContext, useContext } from 'react';
import type { FindingSeverity } from '@/lib/bindings/FindingSeverity';

/** Schwere der Befunde einer Phase nach ihrem Eintrag; die Randnotiz eines Befunds im Code zeigt sie als Schild. */
export const ReportSeverityContext = createContext<ReadonlyMap<number, FindingSeverity>>(new Map());

export function useSeverityOf(entry: number | null): FindingSeverity | null {
  const map: ReadonlyMap<number, FindingSeverity> = useContext(ReportSeverityContext);
  return entry === null ? null : (map.get(entry) ?? null);
}
