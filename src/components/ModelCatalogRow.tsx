import { useId } from 'react';
import type { ReactElement } from 'react';
import type { CatalogModel } from '@/lib/bindings/CatalogModel';
import {
  formatContextTokens,
  formatMaxOutput,
  formatModelEfforts,
  formatUsdPrice,
  isCatalogModelUncensored,
  isCatalogModelUsable,
  modelDisplayName,
} from '@/lib/modelCatalog';
import './ModelCatalogRow.css';

interface ModelCatalogRowProps {
  model: CatalogModel;
  providerName: string;
  isDefault: boolean;
  isCurrent: boolean;
  isSettings: boolean;
  isStale: boolean;
  isOpen: boolean;
  onToggle: () => void;
  onChoose: (model: CatalogModel) => void;
}

export function ModelCatalogRow({
  model,
  providerName,
  isDefault,
  isCurrent,
  isSettings,
  isStale,
  isOpen,
  onToggle,
  onChoose,
}: ModelCatalogRowProps): ReactElement {
  const detailId: string = useId();
  const displayName: string = modelDisplayName(model);
  const isUsable: boolean = !isStale && isCatalogModelUsable(model);
  const isDisabled: boolean = !isUsable || isCurrent;
  const buttonLabel: string = pickLabel(isSettings, isCurrent);
  const buttonAriaLabel: string = pickAriaLabel(displayName, isSettings, isCurrent, isUsable);

  const rowClass: string = [
    'model-catalog-row',
    !isUsable ? 'model-catalog-row--off' : '',
    isCurrent ? 'model-catalog-row--current' : '',
  ]
    .filter(Boolean)
    .join(' ');

  function renderTags(): ReactElement {
    return (
      <>
        {isDefault && (
          <span className="model-catalog-row__tag model-catalog-row__tag--std">Standard</span>
        )}
        {model.vision === true && <span className="model-catalog-row__tag">Bilder</span>}
        {model.code && <span className="model-catalog-row__tag">Code</span>}
        {model.privacy === 'private' && <span className="model-catalog-row__tag">Privat</span>}
        {isCatalogModelUncensored(model) && (
          <span className="model-catalog-row__tag">Unzensiert</span>
        )}
        {model.beta && <span className="model-catalog-row__tag">Beta</span>}
        {model.offline && <span className="model-catalog-row__tag">Offline</span>}
        {model.tools === false && (
          <span className="model-catalog-row__tag">ohne Werkzeuge – für Agenten ungeeignet</span>
        )}
      </>
    );
  }

  function renderDetail(): ReactElement {
    return (
      <div id={detailId} className="model-catalog-row__detail">
        {model.description !== null && <p lang="en">{model.description}</p>}
        <dl>
          <dt>Max. Ausgabe</dt>
          <dd>{formatMaxOutput(model.maxOutput)}</dd>
          <dt>Cache lesen</dt>
          <dd>{formatCachePrice(model.cacheReadUsdPerMillion)}</dd>
          <dt>Cache schreiben</dt>
          <dd>{formatCachePrice(model.cacheWriteUsdPerMillion)}</dd>
          <dt>Werkzeuge</dt>
          <dd>{toolsLabel(model.tools)}</dd>
          <dt>Denkaufwand</dt>
          <dd>{formatModelEfforts(model)}</dd>
          <dt>Datenschutz</dt>
          <dd>{privacyText(model.privacy, providerName)}</dd>
        </dl>
      </div>
    );
  }

  return (
    <div className={rowClass}>
      <div className="model-catalog-row__line">
        <button
          type="button"
          className="model-catalog-row__open"
          aria-expanded={isOpen}
          aria-controls={isOpen ? detailId : undefined}
          onClick={onToggle}
        >
          <span className="model-catalog-row__title">
            {displayName} {renderTags()}
          </span>
          <span className="model-catalog-row__id">{model.id}</span>
        </button>
        <span className="model-catalog-row__num">
          {formatContextTokens(model.contextTokens)}
          <small>Kontext</small>
        </span>
        <span className="model-catalog-row__num">
          {formatUsdPrice(model.inputUsdPerMillion)} / {formatUsdPrice(model.outputUsdPerMillion)} $
          <small>Ein / Aus je Mio.</small>
        </span>
        <button
          type="button"
          className={`model-catalog-row__pick${isCurrent ? ' model-catalog-row__pick--quiet' : ''}`}
          aria-label={buttonAriaLabel}
          disabled={isDisabled}
          onClick={(): void => {
            onChoose(model);
          }}
        >
          {buttonLabel}
        </button>
      </div>
      {isOpen && renderDetail()}
    </div>
  );
}

function pickLabel(isSettings: boolean, isCurrent: boolean): string {
  if (isSettings) {
    return isCurrent ? 'Ist Standard' : 'Als Standard';
  }
  return isCurrent ? 'Gewählt' : 'Wählen';
}

function pickAriaLabel(
  displayName: string,
  isSettings: boolean,
  isCurrent: boolean,
  isUsable: boolean,
): string {
  if (isSettings) {
    if (isCurrent) {
      return `${displayName} ist Standard`;
    }
    return isUsable ? `${displayName} als Standard wählen` : `${displayName} nicht verfügbar`;
  }
  if (isCurrent) {
    return `${displayName} ist gewählt`;
  }
  return isUsable ? `${displayName} wählen` : `${displayName} nicht verfügbar`;
}

function formatCachePrice(value: string | null): string {
  if (value === null) {
    return '–';
  }
  return `${formatUsdPrice(value)} $ je Mio. Token`;
}

function toolsLabel(tools: boolean | null): string {
  if (tools === null) {
    return 'unbekannt';
  }
  return tools ? 'verfügbar' : 'nicht unterstützt';
}

function privacyText(privacy: CatalogModel['privacy'], providerName: string): string {
  if (privacy === 'private') {
    return `Privat: ${providerName} speichert und trainiert nicht`;
  }
  if (privacy === 'anonymized') {
    return 'Anonymisiert: geht ohne deine Kennung an den Hersteller';
  }
  return 'unbekannt';
}
