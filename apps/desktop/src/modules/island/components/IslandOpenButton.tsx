import type { IslandPlacement } from '@/modules/dock/interfaces/islandPlacement';
import { ISLAND_TEXTS } from '@/modules/island/constants/texts';
import { getRestStyle } from '@/modules/island/utils/islandStyles';
import { cx } from '@/shared/utils/classNames';

interface IslandOpenButtonProps {
  placement : IslandPlacement;
  onOpen    : () => void;
}

// The closed island that opens with a click (the bubble, or the pill if Ajustes says so) is a real button
// all over: a click (or Enter and Space with the focus) opens it. Pressing and moving drags it instead
// (the gesture is heard by the island around it).
export const IslandOpenButton = ({ placement, onOpen }: IslandOpenButtonProps) => (
  <button
    type="button"
    aria-label={ISLAND_TEXTS.open}
    onClick={onOpen}
    className={cx(
      'absolute cursor-pointer bg-transparent focus-visible:outline-2 focus-visible:outline-mint',
      placement.kind === 'bubble' ? 'rounded-full focus-visible:outline-offset-2' : 'rounded-[14px] focus-visible:-outline-offset-2',
    )}
    style={getRestStyle(placement)}
  />
);
