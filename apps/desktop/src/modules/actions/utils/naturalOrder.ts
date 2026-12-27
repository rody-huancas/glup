import { getFileName } from '@/modules/actions/utils/paths';

// Numbers compared as numbers: "audio 2" before "audio 10".
const NAMES = new Intl.Collator('es', { numeric: true, sensitivity: 'base' });

const compare = (a: string, b: string): number => NAMES.compare(getFileName(a), getFileName(b)) || NAMES.compare(a, b);

// The files of one drop by name: Windows gives them starting with the one that was grabbed.
export const naturalOrder = (paths: string[]): string[] => [...paths].sort(compare);
