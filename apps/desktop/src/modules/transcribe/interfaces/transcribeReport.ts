// What Rust answers once every file was listened to (services/transcribe/mod.rs).
export interface TranscribeReport {
  text      : string;
  subtitles : string;
  seconds   : number;
  cancelled : boolean;
  entryId   : string | null;
  // Every file of the batch, in order, the ones that joined it included.
  paths     : string[];
}
