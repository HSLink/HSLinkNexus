import { invoke } from '@tauri-apps/api/core';

export async function copy_file(src: string, dst: string) {
  return invoke<string>('copy_file', { src, dst });
}
