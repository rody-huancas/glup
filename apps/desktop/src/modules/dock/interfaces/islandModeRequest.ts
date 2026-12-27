import type { IslandOpen } from '@/modules/dock/types/islandOpen';
import type { IslandRest } from '@/modules/dock/types/islandRest';

// "Cómo se muestra" as Rust saves it: what is not sent stays as it was.
export interface IslandModeRequest {
  rest?        : IslandRest;
  open?        : IslandOpen;
  revealDelay? : number;
  introSeen?   : boolean;
}
