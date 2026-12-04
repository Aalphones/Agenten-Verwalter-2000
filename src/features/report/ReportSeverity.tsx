import type { ReactElement } from 'react';
import { SEVERITY_LABEL } from '@/features/report/reportTexts';
import type { FindingSeverity } from '@/lib/bindings/FindingSeverity';
import './ReportSeverity.css';

interface ReportSeverityProps {
  severity: FindingSeverity;
}

/** Schild der Schwere eines Befunds; immer mit Wort, nie nur Farbe. */
export function ReportSeverity({ severity }: ReportSeverityProps): ReactElement {
  return (
    <span className={`report-severity report-severity--${severity}`}>
      {SEVERITY_LABEL[severity]}
    </span>
  );
}
