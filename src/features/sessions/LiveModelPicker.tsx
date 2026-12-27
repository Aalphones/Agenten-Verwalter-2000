import type { ComponentProps, ReactElement } from 'react';
import { ModelPicker } from '@/components/ModelPicker';
import { useAgentAvailability } from '@/features/sessions/useAgentAvailability';
import { useModelProviders } from '@/features/sessions/useModelProviders';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';

type LiveModelPickerProps = Omit<ComponentProps<typeof ModelPicker>, 'availability' | 'providers'>;

/** Das Modellmenü mit der Verfügbarkeit des Core. Das Menü hängt erst beim Öffnen ein, damit
 *  fragt jedes Öffnen neu nach. */
export function LiveModelPicker(props: LiveModelPickerProps): ReactElement {
  const availability: AgentAvailability = useAgentAvailability(props.value.operatingMode);
  const providers = useModelProviders(props.place !== 'settings');
  return <ModelPicker {...props} availability={availability} providers={providers} />;
}
