import type { ReactElement } from 'react';
import { ReportDisclosure } from '@/features/report/ReportDisclosure';
import { ReportScreen } from '@/features/report/ReportScreen';
import { SCREENS_TITLE, pluralize } from '@/features/report/reportTexts';
import type { ReportScreen as ReportScreenData } from '@/lib/bindings/ReportScreen';
import './ReportScreens.css';

interface ReportScreensProps {
  /** Bereich der Phase (`scopeOf`). */
  scope: string;
  screens: readonly ReportScreenData[];
}

function summaryOf(screens: readonly ReportScreenData[]): string {
  const deviations: number = screens.filter(
    (screen: ReportScreenData) => screen.deviation !== null,
  ).length;
  const text: string = pluralize(screens.length, 'Bildschirm', 'Bildschirme');
  return deviations > 0 ? `${text}, ${String(deviations)} mit Abweichung` : text;
}

/** Die Sichtabnahme einer Phase: je Bildschirm die Fotos der Station neben dem Entwurf, in Aufruf-Reihenfolge. */
export function ReportScreens({ scope, screens }: ReportScreensProps): ReactElement {
  return (
    <section className="report-screens" id="report-screens">
      <ReportDisclosure icon="image" title={SCREENS_TITLE} summary={summaryOf(screens)}>
        {screens.map((screen: ReportScreenData) => (
          <ReportScreen key={`screen-${String(screen.entry)}`} scope={scope} screen={screen} />
        ))}
      </ReportDisclosure>
    </section>
  );
}
