import { useRef } from 'react';
import type { ReactElement } from 'react';
import { ReportFigureFrame } from '@/features/report/ReportFigureFrame';
import { hasDiff, mermaidView, readableClasses } from '@/features/report/mermaidDiff';
import {
  DIAGRAM_FAILED_TITLE,
  DIAGRAM_LOADING_TEXT,
  LEGEND_ADDED_LABEL,
  LEGEND_CHANGED_LABEL,
  LEGEND_UNCHANGED_LABEL,
  PICTURE_ARCHITECTURE_LABEL,
  PICTURE_FLOW_LABEL,
  SUMMARY_ORIGIN,
} from '@/features/report/reportTexts';
import { useMermaid, type MermaidDrawing } from '@/features/report/useMermaid';
import { useVisibleOnce } from '@/features/report/useVisibleOnce';
import type { SummaryPicture } from '@/lib/bindings/SummaryPicture';
import {
  REPAIRED_TITLE,
  repairsText,
  stripFence,
  stripInit,
  type MermaidRepair,
  type RepairedMermaid,
} from '@/lib/mermaidCore';
import { useColorSchemeVersion } from '@/lib/useColorSchemeVersion';
import './ReportDiagram.css';
import './ReportSummaryPicture.css';

interface ReportSummaryPictureProps {
  picture: SummaryPicture;
}

/** Das Gesamtbild des Fazits: ein Mermaid-Bild mit Rahmen, Schild „Ablauf“ oder „Aufbau“ und der Legende neu/geändert. */
export function ReportSummaryPicture({ picture }: ReportSummaryPictureProps): ReactElement {
  const canvasRef = useRef<HTMLDivElement>(null);
  // Die Farben des Unterschieds stehen im Mermaid-Text; ein neues Farbschema rechnet ihn neu.
  useColorSchemeVersion();
  const isVisible: boolean = useVisibleOnce(canvasRef);
  const unfenced: RepairedMermaid = stripFence(picture.mermaid);
  const cleaned: RepairedMermaid = stripInit(unfenced.code);
  const code: string = readableClasses(cleaned.code);
  const view: string = hasDiff(code) ? mermaidView(code, 'diff') : code;
  const drawing: MermaidDrawing = useMermaid(view, isVisible);
  const repairs: readonly MermaidRepair[] =
    drawing.kind === 'ready' ? [...unfenced.repairs, ...cleaned.repairs, ...drawing.repairs] : [];

  function renderCanvas(): ReactElement {
    if (drawing.kind === 'ready') {
      return (
        <div className="report-diagram__svg" dangerouslySetInnerHTML={{ __html: drawing.svg }} />
      );
    }
    if (drawing.kind === 'failed') {
      return (
        <p className="report-diagram__failed">
          <b>{DIAGRAM_FAILED_TITLE}</b> {drawing.message}
        </p>
      );
    }
    return <p className="report-diagram__waiting">{DIAGRAM_LOADING_TEXT}</p>;
  }

  return (
    <div className="report-summary-picture">
      <ReportFigureFrame
        icon="image"
        caption={picture.caption}
        by={SUMMARY_ORIGIN}
        tag={picture.view === 'flow' ? PICTURE_FLOW_LABEL : PICTURE_ARCHITECTURE_LABEL}
      >
        <div ref={canvasRef} className="report-diagram__canvas">
          {renderCanvas()}
        </div>
        {repairs.length > 0 && (
          <p className="report-diagram__repaired">
            <b>{REPAIRED_TITLE}</b> {repairsText(repairs)}
          </p>
        )}
        <p className="report-diagram__legend">
          <span className="report-diagram__legend-add">{LEGEND_ADDED_LABEL}</span>
          <span className="report-diagram__legend-chg">{LEGEND_CHANGED_LABEL}</span>
          <span className="report-summary-picture__plain">{LEGEND_UNCHANGED_LABEL}</span>
        </p>
      </ReportFigureFrame>
    </div>
  );
}
