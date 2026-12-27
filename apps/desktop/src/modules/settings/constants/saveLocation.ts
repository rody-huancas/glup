import type { SettingsView } from '@/modules/settings/interfaces/appSettings';
import type { SaveOption } from '@/modules/settings/interfaces/saveOption';

export const SAVE_TEXTS = {
  label         : 'Guardar en:',
  folderMissing : 'La carpeta elegida ya no está; guardo en la misma carpeta.',
  pickTitle     : 'Dónde guardo lo que hago',
  defaultTitle  : 'Dónde guardar por defecto',
};

export const SAVE_OPTIONS: SaveOption[] = [
  { mode: 'same', label: 'Misma carpeta' },
  { mode: 'glup', label: 'Carpeta "Glup"' },
  { mode: 'custom', label: 'Elegir carpeta…' },
];

export const DEFAULT_SETTINGS: SettingsView = {
  saveMode              : 'same',
  customFolder          : null,
  bundleZip             : false,
  keepLocation          : false,
  reduceLevel           : 'normal',
  // Seen until the real settings say otherwise, so the welcome never flashes.
  welcomeSeen           : true,
  notificationsOff      : false,
  transcribeLevel       : 'fast',
  transcribeGpu         : 'auto',
  gpuBlocked            : [],
  screenTextShortcut    : null,
  screenTextShortcutOff : false,
  screenTextHistoryOff  : false,
  clipboardOn           : false,
  clipboardLimit        : null,
  clipboardExcluded     : [],
  clipboardShortcut     : null,
  clipboardShortcutOff  : false,
  islandDock            : null,
  islandRest            : 'pill',
  islandBubble          : null,
  islandOpen            : 'hover',
  revealDelay           : null,
  hiddenIntroSeen       : false,
  islandShortcut        : null,
  islandShortcutOff     : false,
  islandBorder          : 'soft',
  favoriteTools         : [],
  historySeenAt         : null,
  dismissedTips         : [],
  explorerMenuOff       : false,
  sendToOff             : false,
  autostart             : null,
  userName              : null,
  folderMissing         : false,
};

export const SETTINGS_TEXTS = {
  title    : 'Ajustes',
  subtitle : 'Cómo arranco y dónde guardo lo que hago.',
};
