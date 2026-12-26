import { invoke } from '@tauri-apps/api/core';

export function hslink_find_bl() {
  return invoke<string | null>('find_bl');
}
