import type { FileSelection } from '@/modules/actions/interfaces/fileSelection';

// notice: why the files were refused (for example a PDF with a password), when there is a reason.
export interface LoadResult {
  selection : FileSelection | null;
  notice    : string | null;
  // They went to the end of the batch that was still running: there is nothing to choose.
  joined    : boolean;
}
