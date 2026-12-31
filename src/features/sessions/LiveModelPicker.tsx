import type { ComponentProps, ReactElement } from 'react';
import { ModelPicker } from '@/components/ModelPicker';
import { useAgentAvailability } from '@/features/sessions/useAgentAvailability';
import { useModelProviders } from '@/features/sessions/useModelProviders';
import { cloudEffort } from '@/lib/agentChoice';
import type { AgentChoice } from '@/lib/agentChoice';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { Effort } from '@/lib/bindings/Effort';

interface LiveModelPickerProps extends Omit<
  ComponentProps<typeof ModelPicker>,
  'availability' | 'providers' | 'onChange' | 'onPreselect'
> {
  effort?: Effort | undefined;
  onChange: (choice: AgentChoice, cloudEffort?: Effort) => void;
  onPreselect?: ((choice: AgentChoice, cloudEffort?: Effort) => void) | undefined;
}

/** Das Modellmenü mit der Verfügbarkeit des Core. Das Menü hängt erst beim Öffnen ein, damit
 *  fragt jedes Öffnen neu nach. */
export function LiveModelPicker({
  effort,
  onChange,
  onPreselect,
  ...props
}: LiveModelPickerProps): ReactElement {
  const availability: AgentAvailability = useAgentAvailability(props.value.operatingMode);
  const providers = useModelProviders(props.place !== 'settings');
  return (
    <ModelPicker
      {...props}
      availability={availability}
      providers={providers}
      onChange={(choice, cloudModel): void => {
        onChange(
          choice,
          cloudModel !== undefined && effort !== undefined
            ? cloudEffort(cloudModel, effort)
            : undefined,
        );
      }}
      onPreselect={
        onPreselect === undefined
          ? undefined
          : (choice, cloudModel): void => {
              onPreselect(
                choice,
                cloudModel !== undefined && effort !== undefined
                  ? cloudEffort(cloudModel, effort)
                  : undefined,
              );
            }
      }
    />
  );
}
