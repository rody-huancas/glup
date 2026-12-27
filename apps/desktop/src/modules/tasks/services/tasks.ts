import { invoke } from '@tauri-apps/api/core';
import type { TaskRecord } from '@/modules/tasks/interfaces/taskRecord';
import { ADD_TASK_FILES, DISMISS_TASK, GET_ACTIVE_TASKS, TAKE_TASK_FILES } from '@/shared/constants/events';

export const getActiveTasks = (): Promise<TaskRecord[]> => invoke<TaskRecord[]>(GET_ACTIVE_TASKS);

// Files dropped while the task goes on, at the end of its batch; false when it was already finishing.
export const addTaskFiles = (taskId: string, paths: string[]): Promise<boolean> => invoke<boolean>(ADD_TASK_FILES, { taskId, paths });

// For the tasks that run here ("Sacar texto"): what joined since the last time. Nothing closes the batch.
export const takeTaskFiles = (taskId: string): Promise<string[]> => invoke<string[]>(TAKE_TASK_FILES, { taskId });

export const dismissTask = (id: string): Promise<void> => invoke(DISMISS_TASK, { id });
