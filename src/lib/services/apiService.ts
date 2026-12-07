import { invoke } from '@tauri-apps/api/core';

const isTauriRuntime = () => typeof window !== 'undefined' && Boolean((window as Window & { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__);

// The local HTTP API runs entirely in Rust (src-tauri/src/api.rs, documented
// in docs/api.md) so it works while the window is hidden. This is just the
// Settings side: turning it on/off, the port, and the token.
export interface ApiStatus {
  enabled: boolean;
  port: number;
  token: string;
  running: boolean;
  // Why it isn't running despite being enabled - usually the port is taken.
  error: string | null;
}

// Payload of the event Rust emits after the API creates a note.
export interface ApiNoteCreated {
  id: number;
  parentId: number | null;
  show: boolean;
}

export const API_NOTE_CREATED_EVENT = 'api:note-created';

export class ApiService {
  async get(): Promise<ApiStatus | null> {
    if (!isTauriRuntime()) return null;
    return await invoke<ApiStatus>('get_api_settings');
  }

  async setEnabled(enabled: boolean): Promise<ApiStatus> {
    return await invoke<ApiStatus>('set_api_enabled', { enabled });
  }

  async setPort(port: number): Promise<ApiStatus> {
    return await invoke<ApiStatus>('set_api_port', { port });
  }

  async regenerateToken(): Promise<ApiStatus> {
    return await invoke<ApiStatus>('regenerate_api_token');
  }
}

// Tells Rust whether a cloud notebook is open, so the API refuses to write
// into a local database the user isn't looking at. Best-effort: outside
// Tauri there's no API to tell.
export function reportCloudBackendActive(active: boolean): void {
  if (!isTauriRuntime()) return;
  void invoke('set_cloud_backend_active', { active }).catch(() => {});
}
