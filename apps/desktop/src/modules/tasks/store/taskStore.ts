import { listen } from '@tauri-apps/api/event';
import { ACTIONS } from '@/modules/actions/constants/actions';
import type { ActionProgress } from '@/modules/actions/interfaces/actionReport';
import type { ActionResult } from '@/modules/actions/interfaces/actionResult';
import type { FileInfo } from '@/modules/actions/interfaces/fileInfo';
import { cancelAction } from '@/modules/actions/services/runAction';
import { failedResult, summarizeReport } from '@/modules/actions/utils/result';
import { TASK_TEXTS } from '@/modules/tasks/constants/tasks';
import type { Task } from '@/modules/tasks/interfaces/task';
import type { TaskRecord } from '@/modules/tasks/interfaces/taskRecord';
import type { TaskReveal } from '@/modules/tasks/interfaces/taskReveal';
import type { TaskSpec } from '@/modules/tasks/interfaces/taskSpec';
import type { PageId } from '@/modules/main-window/types/pageId';
import { ownerOfAction } from '@/modules/tasks/utils/taskOwner';
import { summaryToResult, toTaskResult } from '@/modules/tasks/utils/taskResult';
import { addTaskFiles, dismissTask, getActiveTasks } from '@/modules/tasks/services/tasks';
import { ACTION_PROGRESS_EVENT, TASK_FINISHED_EVENT } from '@/shared/constants/events';

// Module-level store, independent of React and of the island: tasks keep running and their results
// stay here whatever happens to the panel. One task runs at a time; the rest wait in order.
let tasks: Task[]  = [];
let started        = false;
const listeners    = new Set<() => void>();
const specs        = new Map<string, TaskSpec>();
const cancelled    = new Set<string>();
// The files that joined each task while it waited or ran.
const joined       = new Map<string, FileInfo[]>();
// Tasks that finished with the island collapsed, until the next opening.
let reveals: TaskReveal[] = [];

const emit = () => listeners.forEach((listener) => listener());

const setTasks = (next: Task[]) => {
  tasks = next;
  emit();
};

const update = (id: string, change: Partial<Task>) => setTasks(tasks.map((task) => (task.id === id ? { ...task, ...change } : task)));

const find = (id: string): Task | undefined => tasks.find((task) => task.id === id);

const createId = (): string => `task-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;

const finish = (id: string, result: ActionResult) => {
  if (find(id)?.status !== 'running') return;

  update(id, { status: 'done', result, progress: null, cancelling: false, finishedAt: Date.now() });
  specs.delete(id);
  cancelled.delete(id);
  joined.delete(id);
  pump();
};

// Starts the next queued task when nothing is running.
const pump = () => {
  if (tasks.some((task) => task.status === 'running')) return;

  const next = tasks.find((task) => task.status === 'queued');
  const spec = next ? specs.get(next.id) : undefined;
  if (!next || !spec) return;

  update(next.id, { status: 'running' });

  void spec
    .run({
      taskId      : next.id,
      onProgress  : (progress) => update(next.id, { progress }),
      isCancelled : () => cancelled.has(next.id),
    })
    .then(toTaskResult)
    .catch((error: unknown) => failedResult(String(error)))
    .then((result) => finish(next.id, result));
};

const resultOf = (record: TaskRecord): ActionResult | null => {
  if (record.report) return summarizeReport(record.report);
  if (record.summary) return summaryToResult(record.summary);
  return record.error ? failedResult(record.error) : null;
};

const titleOf = (record: TaskRecord): string =>
  ACTIONS.find((action) => action.id === record.actionId)?.label ?? TASK_TEXTS.restored;

// After a reload, tasks Rust still knows about come back (running ones finish through the event).
const restore = async () => {
  const records = await getActiveTasks().catch((): TaskRecord[] => []);
  const missing = records.filter((record) => !find(record.id));

  if (missing.length === 0) return;

  setTasks([
    ...tasks,
    ...missing.map((record): Task => ({
      id         : record.id,
      title      : titleOf(record),
      actionId   : ACTIONS.find((action) => action.id === record.actionId)?.id ?? null,
      type       : null,
      fileCount  : record.report?.total ?? 1,
      status     : record.finished ? 'done' : 'running',
      progress   : record.progress,
      result     : record.finished ? resultOf(record) : null,
      cancelling : false,
      grows      : false,
      owner      : ownerOfAction(record.actionId),
      finishedAt : record.finished ? Date.now() : null,
      createdAt  : Date.now(),
    })),
  ]);
};

const start = () => {
  if (started) return;
  started = true;

  void listen<ActionProgress>(ACTION_PROGRESS_EVENT, ({ payload }) => {
    if (payload.taskId && find(payload.taskId)?.status === 'running') update(payload.taskId, { progress: payload });
  });

  // Covers tasks without a local promise (restored after a reload); the others finish through their promise.
  void listen<TaskRecord>(TASK_FINISHED_EVENT, ({ payload }) => {
    const result = resultOf(payload);
    if (result && !specs.has(payload.id)) finish(payload.id, result);
  });

  void restore();
};

export const subscribeTasks = (listener: () => void): (() => void) => {
  start();
  listeners.add(listener);
  return () => listeners.delete(listener);
};

export const getTasks = (): Task[] => tasks;

export const enqueueTask = (spec: TaskSpec): string => {
  const id = createId();

  specs.set(id, spec);
  setTasks([
    ...tasks,
    { id, title: spec.title, actionId: spec.actionId ?? null, type: spec.type, fileCount: spec.fileCount, status: 'queued', progress: null, result: null, cancelling: false, grows: spec.titleWith !== undefined, owner: spec.owner, finishedAt: null, createdAt: Date.now() },
  ]);

  pump();
  return id;
};

// Files dropped while the task waits or runs go at the end of its batch. False when it was already
// finishing (Rust says so, in the same step as it looks for more): they need a batch of their own.
export const joinTask = async (id: string, files: FileInfo[]): Promise<boolean> => {
  const titleWith = specs.get(id)?.titleWith;
  if (!titleWith) return false;

  const accepted = await addTaskFiles(id, files.map((file) => file.path)).catch(() => false);
  const task     = find(id);
  if (!accepted || !task || task.status === 'done') return false;

  const added = [...(joined.get(id) ?? []), ...files];
  joined.set(id, added);
  update(id, { title: titleWith(added), fileCount: task.fileCount + files.length });
  return true;
};

// A queued task just leaves the line; a running one stops between files.
export const cancelTask = (id: string) => {
  const task = find(id);
  if (!task) return;

  if (task.status === 'queued') {
    specs.delete(id);
    joined.delete(id);
    setTasks(tasks.filter((item) => item.id !== id));
    void dismissTask(id).catch(() => undefined);
    return;
  }

  if (task.status === 'running' && !task.cancelling) {
    cancelled.add(id);
    update(id, { cancelling: true });
    void cancelAction(id);
  }
};

// Closing a result (x or Volver), or new files on its screen, takes it away.
export const dismissTaskResult = (id: string) => {
  if (find(id)?.status !== 'done') return;

  setTasks(tasks.filter((task) => task.id !== id));
  void dismissTask(id).catch(() => undefined);
};

// New files came: the results of that screen from before make room for them.
export const dismissResults = (owner: PageId) =>
  tasks.filter((task) => task.owner === owner && task.status === 'done').forEach((task) => dismissTaskResult(task.id));

// The island finished a task while collapsed: remember its owner screen for the next opening.
export const markForReveal = (id: string) => {
  const task = find(id);
  if (task) reveals = [...reveals, { owner: task.owner, finishedAt: task.finishedAt ?? Date.now() }];
};

// The finished tasks waiting to be seen, and forget them (the opening decides with pickOpenPage).
export const takeReveals = (): TaskReveal[] => {
  const pending = reveals;
  reveals       = [];
  return pending;
};
