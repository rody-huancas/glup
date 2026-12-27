import { useId } from 'react';
import { LookOption } from '@/modules/dock/components/LookOption';
import { ISLAND_OPENS } from '@/modules/dock/constants/dock';
import { OPEN_TEXTS } from '@/modules/dock/constants/texts';
import type { IslandOpen } from '@/modules/dock/types/islandOpen';
import type { IslandRest } from '@/modules/dock/types/islandRest';

interface IslandOpenSettingProps {
  rest     : IslandRest;
  open     : IslandOpen;
  onChoose : (open: IslandOpen) => void;
}

// Ajustes › General › "Abrir la isla": the cursor resting on it, or only a click. The bubble has no choice.
export const IslandOpenSetting = ({ rest, open, onChoose }: IslandOpenSettingProps) => {
  const titleId = useId();

  return (
    <div className="flex flex-col gap-2.5">
      <span id={titleId} className="text-[11px] leading-5 font-semibold text-text">{OPEN_TEXTS.title}</span>
      {rest === 'bubble' ? (
        <p className="text-[11px] leading-4 text-muted">{OPEN_TEXTS.bubble}</p>
      ) : (
        <div role="radiogroup" aria-labelledby={titleId} className="flex max-w-[600px] gap-2">
          {ISLAND_OPENS.map((option) => {
            const { label, hint, hidden } = OPEN_TEXTS.options[option];
            return <LookOption key={option} label={label} hint={rest === 'hidden' ? hidden : hint} selected={open === option} onChoose={() => onChoose(option)} />;
          })}
        </div>
      )}
    </div>
  );
};
