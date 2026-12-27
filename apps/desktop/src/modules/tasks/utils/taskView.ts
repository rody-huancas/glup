import { progressFraction } from '@/modules/actions/utils/progressView';
import type { Task } from '@/modules/tasks/interfaces/task';

const latestDone = (tasks: Task[]): Task | null =>
  tasks
    .filter((task) => task.status === 'done')
    .reduce<Task | null>((latest, task) => (!latest || (task.finishedAt ?? 0) >= (latest.finishedAt ?? 0) ? task : latest), null);

// The task the panel shows: the one running, otherwise the latest result not closed yet.
export const getVisibleTask = (tasks: Task[]): Task | null => getRunningTask(tasks) ?? latestDone(tasks);

export const getRunningTask = (tasks: Task[]): Task | null => tasks.find((task) => task.status === 'running') ?? null;

export const getQueuedCount = (tasks: Task[]): number => tasks.filter((task) => task.status === 'queued').length;

// 0 to 1 while something is counted; null (a moving bar) otherwise, as in the task card.
export const getTaskFraction = (task: Task): number | null => progressFraction(task.progress);
