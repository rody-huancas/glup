import { describe, expect, it } from 'vitest';
import type { FileInfo } from '@/modules/actions/interfaces/fileInfo';
import type { FileSelection } from '@/modules/actions/interfaces/fileSelection';
import { createSelection } from '@/modules/actions/utils/selection';
import type { Task } from '@/modules/tasks/interfaces/task';
import { findGrowingTask } from '@/modules/tasks/utils/growingTask';

const file = (kind: FileInfo['kind'], name: string): FileInfo => ({ path: `C:\\${name}`, name, extension: name.split('.').pop() ?? '', size: 10, kind, pages: null, protected: false, duration: null, width: null, height: null });

const select = (...files: FileInfo[]): FileSelection => {
  const selection = createSelection({ paths: files.map((item) => item.path), files });
  if (!selection) throw new Error('sin selección');
  return selection;
};

const task = (change: Partial<Task>): Task => ({
  id         : 'batch',
  title      : 'batch',
  actionId   : 'transcribe',
  type       : 'audio',
  fileCount  : 2,
  status     : 'running',
  progress   : null,
  result     : null,
  cancelling : false,
  grows      : true,
  owner      : 'home',
  finishedAt : null,
  createdAt  : 0,
  ...change,
});

const AUDIO = file('audio', 'nota.ogg');
const VIDEO = file('video', 'clase.mp4');
const PHOTO = file('image', 'foto.png');

describe('findGrowingTask', () => {
  it('more audios join the batch that is waiting or running', () => {
    expect(findGrowingTask({ tasks: [task({})], selection: select(AUDIO) })?.id).toBe('batch');
    expect(findGrowingTask({ tasks: [task({ status: 'queued' })], selection: select(AUDIO) })?.id).toBe('batch');
    expect(findGrowingTask({ tasks: [task({})], selection: select(VIDEO) })?.id).toBe('batch');
  });

  it('a finished batch, or one being cancelled, takes no more', () => {
    expect(findGrowingTask({ tasks: [task({ status: 'done' })], selection: select(AUDIO) })).toBeNull();
    expect(findGrowingTask({ tasks: [task({ cancelling: true })], selection: select(AUDIO) })).toBeNull();
  });

  it('other files, or tasks that make one thing of all of them, start on their own', () => {
    expect(findGrowingTask({ tasks: [task({})], selection: select(PHOTO) })).toBeNull();
    expect(findGrowingTask({ tasks: [task({ actionId: 'to-pdf', type: 'image', grows: false })], selection: select(PHOTO) })).toBeNull();
    // «Reducir peso» exists for videos too, but with other options.
    expect(findGrowingTask({ tasks: [task({ actionId: 'compress', type: 'image' })], selection: select(VIDEO) })).toBeNull();
    // «A JPG» only takes photos of iPhone.
    expect(findGrowingTask({ tasks: [task({ actionId: 'to-jpg', type: 'image' })], selection: select(PHOTO) })).toBeNull();
  });

  it('joins the last batch, never one before it nor one of another screen', () => {
    const compress = task({ id: 'photos', actionId: 'compress', type: 'image' });
    expect(findGrowingTask({ tasks: [compress, task({ status: 'queued' })], selection: select(PHOTO) })).toBeNull();
    expect(findGrowingTask({ tasks: [compress, task({ id: 'scan', owner: 'cleanup', grows: false })], selection: select(PHOTO) })?.id).toBe('photos');
  });
});
