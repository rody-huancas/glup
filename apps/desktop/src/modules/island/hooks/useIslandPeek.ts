import { useEffect } from 'react';
import { ISLAND_TIMING } from '@/modules/island/constants/island';

interface UseIslandPeekParams {
  // The cursor rests against the edge of a hidden island that opens with a click.
  peeks  : boolean;
  // The pill is out and the cursor is not on it.
  hides  : boolean;
  // How long the cursor rests there before it comes out (ms, from Ajustes).
  reveal : number;
  onPeek : (on: boolean) => void;
  // Fades the pill out and then calls back; stay brings it back if the cursor returns meanwhile.
  vanish : (onGone: () => void) => void;
  stay   : () => void;
}

// Hidden and opened with a click: the edge brings the pill out, and it hides when the cursor leaves it.
export const useIslandPeek = ({ peeks, hides, reveal, onPeek, vanish, stay }: UseIslandPeekParams) => {
  useEffect(() => {
    if (!peeks) return;

    const timer = window.setTimeout(() => onPeek(true), reveal);
    return () => window.clearTimeout(timer);
  }, [peeks, reveal, onPeek]);

  useEffect(() => {
    if (!hides) return;

    const timer = window.setTimeout(() => vanish(() => onPeek(false)), ISLAND_TIMING.leaveDelay);
    return () => {
      window.clearTimeout(timer);
      stay();
    };
  }, [hides, onPeek, vanish, stay]);
};
