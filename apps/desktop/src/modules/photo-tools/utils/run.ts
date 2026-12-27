import { ACTIONS } from '@/modules/actions/constants/actions';
import { GROWING_ACTIONS } from '@/modules/actions/constants/implemented';
import type { RunActionOptions } from '@/modules/actions/interfaces/runAction';
import { runAction } from '@/modules/actions/services/runAction';
import type { ActionId } from '@/modules/actions/types/actionId';
import { getFileName } from '@/modules/actions/utils/paths';
import type { SaveLocation } from '@/modules/settings/interfaces/saveLocation';
import { enqueueTask } from '@/modules/tasks/store/taskStore';

interface QueueParams {
  actionId : ActionId;
  paths    : string[];
  options  : RunActionOptions;
  location : SaveLocation;
}

// What a screen of Imágenes saves: an action on its photos, as a task (progress, Cancelar, ZIP).
export const queuePhotos = ({ actionId, paths, options, location }: QueueParams) => {
  const label   = ACTIONS.find((action) => action.id === actionId)?.label ?? '';
  const titleOf = (count: number) => `${label} · ${count === 1 ? getFileName(paths[0]) : `${count} fotos`}`;
  enqueueTask({
    title     : titleOf(paths.length),
    actionId,
    type      : 'image',
    fileCount : paths.length,
    owner     : 'home',
    titleWith : GROWING_ACTIONS.includes(actionId) ? (added) => titleOf(paths.length + added.length) : undefined,
    run       : ({ taskId }) => runAction({ actionId, paths, options: { ...options, destination: location.destination, bundle: location.bundleZip }, taskId }),
  });
};
