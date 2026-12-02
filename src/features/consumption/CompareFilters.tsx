import type { ChangeEvent, ReactElement } from 'react';
import type { CompareFilter } from '@/lib/bindings/CompareFilter';
import {
  FILTER_MODEL_LABEL,
  FILTER_RANGE_LABEL,
  FILTER_STAGE_LABEL,
  MODEL_ALL_VALUE,
  MODEL_OPTIONS,
  RANGE_OPTIONS,
  STAGE_OPTIONS,
  type FilterOption,
  type RangeOption,
} from './compareTexts';

interface CompareFiltersProps {
  filter: CompareFilter;
  onChange: (filter: CompareFilter) => void;
}

export function CompareFilters({ filter, onChange }: CompareFiltersProps): ReactElement {
  const onStage = (event: ChangeEvent<HTMLSelectElement>): void => {
    onChange({ ...filter, stage: event.target.value });
  };
  const onModel = (event: ChangeEvent<HTMLSelectElement>): void => {
    const value: string = event.target.value;
    onChange({ ...filter, modelFamily: value === MODEL_ALL_VALUE ? null : value });
  };
  return (
    <div className="compare__filters">
      <div className="compare__filter">
        <span className="compare__filter-label">{FILTER_RANGE_LABEL}</span>
        <div className="compare__segment" role="group" aria-label={FILTER_RANGE_LABEL}>
          {RANGE_OPTIONS.map((option: RangeOption): ReactElement => (
            <button
              key={option.label}
              type="button"
              className="compare__segment-button"
              aria-pressed={filter.rangeDays === option.days}
              onClick={(): void => {
                onChange({ ...filter, rangeDays: option.days });
              }}
            >
              {option.label}
            </button>
          ))}
        </div>
      </div>
      <label className="compare__filter">
        <span className="compare__filter-label">{FILTER_STAGE_LABEL}</span>
        <select className="compare__select" value={filter.stage} onChange={onStage}>
          {STAGE_OPTIONS.map((option: FilterOption): ReactElement => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
      </label>
      <label className="compare__filter">
        <span className="compare__filter-label">{FILTER_MODEL_LABEL}</span>
        <select
          className="compare__select"
          value={filter.modelFamily ?? MODEL_ALL_VALUE}
          onChange={onModel}
        >
          {MODEL_OPTIONS.map((option: FilterOption): ReactElement => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}
