import { MIXED_KIND_ACTIONS } from '@/modules/actions/constants/implemented';
import type { FileSelection } from '@/modules/actions/interfaces/fileSelection';
import type { Task } from '@/modules/tasks/interfaces/task';

interface FindParams {
  tasks     : Task[];
  selection : FileSelection;
}

// The batch these files join: the last one of Inicio still waiting or running, when it takes more files
// and does the same with them. Anything else (another kind, a batch being cancelled) starts on its own.
export const findGrowingTask = ({ tasks, selection }: FindParams): Task | null => {
  const last = tasks.filter((task) => task.owner === 'home' && (task.status === 'queued' || task.status === 'running')).at(-1);
  if (!last?.actionId || !last.grows || last.cancelling) return null;

  const { actionId } = last;
  const sameKind     = selection.type === last.type || MIXED_KIND_ACTIONS.includes(actionId);
  return sameKind && selection.actions.some((action) => action.id === actionId) ? last : null;
};
