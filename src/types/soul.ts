// Miroir de src-tauri/src/soul.rs — garder synchronisé.

export interface Soul {
  chat: string;
  work: string;
}

export const EMPTY_SOUL: Soul = { chat: "", work: "" };
