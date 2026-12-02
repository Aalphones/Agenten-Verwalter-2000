import { Fragment, useState, type ReactElement } from 'react';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import type { ReceiptItem } from '@/lib/bindings/ReceiptItem';
import type { Theme } from '@/lib/bindings/Theme';
import type { ThemeSub } from '@/lib/bindings/ThemeSub';
import { ChevronIcon } from './ConsumptionIcons';
import { ConsumptionHelp } from './ConsumptionHelp';
import { ConsumptionShare, shareOf } from './ConsumptionShare';
import {
  COLLAPSE_LABEL,
  COLORED_THEMES,
  COLUMN_CARRIED,
  COLUMN_COST,
  COLUMN_FROM_CALL,
  COLUMN_ITEM,
  COLUMN_SHARE,
  COLUMN_TOKENS,
  EXPAND_LABEL,
  HELP_CARRIED,
  LEGEND_MIN_SHARE,
  REST_COLOR_INDEX,
  STACK_ARIA,
  THEME_BASE_LABEL,
  THEME_BASE_NAME,
  moreText,
} from './consumptionTexts';
import { formatCount, formatShare, formatTokens, formatUsd } from './formatConsumption';

const SEPARATOR = '/';

/** Farbnummer je Thema: die sechs teuersten bekommen eigene Farben, der Rest teilt eine. */
function colorIndexByTheme(themes: Theme[]): Map<string, number> {
  const sorted: Theme[] = [...themes].sort((a: Theme, b: Theme): number => b.usd - a.usd);
  const result: Map<string, number> = new Map<string, number>();
  sorted.forEach((theme: Theme, position: number): void => {
    if (position < COLORED_THEMES) {
      result.set(theme.name, position + 1);
      return;
    }
    result.set(theme.name, REST_COLOR_INDEX);
  });
  return result;
}

function themeLabel(name: string): string {
  if (name === THEME_BASE_NAME) {
    return THEME_BASE_LABEL;
  }
  return name;
}

function colorVar(index: number): string {
  return `var(--color-chart-${String(index)})`;
}

interface ToggleProps {
  open: boolean;
  onToggle: () => void;
}

function Toggle({ open, onToggle }: ToggleProps): ReactElement {
  const className: string = open
    ? 'consumption__toggle consumption__toggle--open'
    : 'consumption__toggle';
  let label: string = EXPAND_LABEL;
  if (open) {
    label = COLLAPSE_LABEL;
  }
  return (
    <button
      type="button"
      className={className}
      aria-expanded={open}
      aria-label={label}
      onClick={onToggle}
    >
      <ChevronIcon size={12} />
    </button>
  );
}

interface ItemRowProps {
  item: ReceiptItem;
  total: number;
}

function ItemRow({ item, total }: ItemRowProps): ReactElement {
  return (
    <tr className="consumption__row consumption__row--item">
      <td className="consumption__name" title={item.detail}>
        {item.label}
      </td>
      <td className="consumption__num" data-label={COLUMN_TOKENS}>
        {formatTokens(item.tokens)}
      </td>
      <td className="consumption__num consumption__hide-md" data-label={COLUMN_FROM_CALL}>
        #{formatCount(item.atCall)}
      </td>
      <td className="consumption__num" data-label={COLUMN_CARRIED}>
        {formatCount(item.carried)}×
      </td>
      <td className="consumption__num" data-label={COLUMN_COST}>
        {formatUsd(item.usd)}
      </td>
      <td className="consumption__num consumption__hide-sm" data-label={COLUMN_SHARE}>
        <ConsumptionShare share={shareOf(item.usd, total)} />
      </td>
    </tr>
  );
}

interface SubRowsProps {
  theme: Theme;
  sub: ThemeSub;
  total: number;
  open: boolean;
  onToggle: () => void;
}

function SubRows({ theme, sub, total, open, onToggle }: SubRowsProps): ReactElement {
  const hasItems: boolean = sub.items.length > 0;
  return (
    <>
      <tr className="consumption__row consumption__row--sub">
        <td className="consumption__name">
          {hasItems ? (
            <Toggle open={open} onToggle={onToggle} />
          ) : (
            <span className="consumption__toggle-gap" />
          )}
          {sub.name}
          <span className="consumption__muted"> · {formatCount(sub.calls)}×</span>
        </td>
        <td className="consumption__num" data-label={COLUMN_TOKENS}>
          {formatTokens(sub.tokens)}
        </td>
        <td className="consumption__hide-md" />
        <td className="consumption__hide-md" />
        <td className="consumption__num" data-label={COLUMN_COST}>
          {formatUsd(sub.usd)}
        </td>
        <td className="consumption__num consumption__hide-sm" data-label={COLUMN_SHARE}>
          <ConsumptionShare share={shareOf(sub.usd, total)} />
        </td>
      </tr>
      {open
        ? sub.items.map((item: ReceiptItem, position: number): ReactElement => (
            <ItemRow
              key={`${theme.name}${SEPARATOR}${sub.name}${SEPARATOR}${String(position)}`}
              item={item}
              total={total}
            />
          ))
        : null}
      {open && sub.more > 0 ? (
        <tr className="consumption__row consumption__row--more">
          <td className="consumption__name consumption__muted" colSpan={6}>
            {moreText(sub.more)}
          </td>
        </tr>
      ) : null}
    </>
  );
}

interface ConsumptionThemesProps {
  receipt: ConsumptionReceipt;
}

export function ConsumptionThemes({ receipt }: ConsumptionThemesProps): ReactElement {
  const [openKeys, setOpenKeys] = useState<ReadonlySet<string>>(new Set<string>());
  const colors: Map<string, number> = colorIndexByTheme(receipt.themes);
  const total: number = receipt.themes.reduce(
    (sum: number, theme: Theme): number => sum + theme.usd,
    0,
  );
  const sorted: Theme[] = [...receipt.themes].sort((a: Theme, b: Theme): number => b.usd - a.usd);

  const toggle = (key: string): void => {
    setOpenKeys((previous: ReadonlySet<string>): ReadonlySet<string> => {
      const next: Set<string> = new Set<string>(previous);
      if (next.has(key)) {
        next.delete(key);
      } else {
        next.add(key);
      }
      return next;
    });
  };

  return (
    <>
      <div className="consumption__stack" role="img" aria-label={STACK_ARIA}>
        {sorted.map((theme: Theme): ReactElement => (
          <span
            key={theme.name}
            className="consumption__stack-part"
            style={{
              width: `${String(shareOf(theme.usd, total) * 100)}%`,
              background: colorVar(colors.get(theme.name) ?? REST_COLOR_INDEX),
            }}
            title={`${themeLabel(theme.name)} ${formatShare(shareOf(theme.usd, total))}`}
          />
        ))}
      </div>
      <ul className="consumption__legend">
        {sorted
          .filter((theme: Theme): boolean => shareOf(theme.usd, total) >= LEGEND_MIN_SHARE)
          .map((theme: Theme): ReactElement => (
            <li key={theme.name} className="consumption__legend-item">
              <span
                className="consumption__dot"
                style={{ background: colorVar(colors.get(theme.name) ?? REST_COLOR_INDEX) }}
              />
              {themeLabel(theme.name)} {formatShare(shareOf(theme.usd, total))}
            </li>
          ))}
      </ul>
      <div className="consumption__table-wrap">
        <table className="consumption__table consumption__table--tree">
          <thead>
            <tr>
              <th>{COLUMN_ITEM}</th>
              <th className="consumption__num">{COLUMN_TOKENS}</th>
              <th className="consumption__num consumption__hide-md">{COLUMN_FROM_CALL}</th>
              <th className="consumption__num consumption__hide-md">
                {COLUMN_CARRIED} <ConsumptionHelp text={HELP_CARRIED} />
              </th>
              <th className="consumption__num">{COLUMN_COST}</th>
              <th className="consumption__num consumption__hide-sm">{COLUMN_SHARE}</th>
            </tr>
          </thead>
          <tbody>
            {sorted.map((theme: Theme): ReactElement => {
              const themeKey: string = theme.name;
              const themeOpen: boolean = openKeys.has(themeKey);
              return (
                <Fragment key={themeKey}>
                  <tr className="consumption__row consumption__row--theme">
                    <td className="consumption__name">
                      <Toggle
                        open={themeOpen}
                        onToggle={(): void => {
                          toggle(themeKey);
                        }}
                      />
                      <span
                        className="consumption__dot"
                        style={{ background: colorVar(colors.get(theme.name) ?? REST_COLOR_INDEX) }}
                      />
                      {themeLabel(theme.name)}
                    </td>
                    <td className="consumption__num" data-label={COLUMN_TOKENS}>
                      {formatTokens(theme.tokens)}
                    </td>
                    <td className="consumption__hide-md" />
                    <td className="consumption__hide-md" />
                    <td className="consumption__num" data-label={COLUMN_COST}>
                      {formatUsd(theme.usd)}
                    </td>
                    <td className="consumption__num consumption__hide-sm" data-label={COLUMN_SHARE}>
                      <ConsumptionShare share={shareOf(theme.usd, total)} emphasized />
                    </td>
                  </tr>
                  {themeOpen
                    ? theme.subs.map((sub: ThemeSub): ReactElement => {
                        const subKey: string = `${themeKey}${SEPARATOR}${sub.name}`;
                        return (
                          <SubRows
                            key={subKey}
                            theme={theme}
                            sub={sub}
                            total={total}
                            open={openKeys.has(subKey)}
                            onToggle={(): void => {
                              toggle(subKey);
                            }}
                          />
                        );
                      })
                    : null}
                </Fragment>
              );
            })}
          </tbody>
        </table>
      </div>
    </>
  );
}
