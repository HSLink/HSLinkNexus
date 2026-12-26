import { invoke } from '@tauri-apps/api/core';
import type { Driver, Identity } from '../devices/manager';

export const probex = {
  protocol: 'ProbeX',
  list: () => invoke<string[]>('probex_list'),
  async open(id: string) {
    const info = await invoke<Omit<Identity, 'model'> | null>('probex_open', { id });
    return info && { ...info, model: 'HSLink-Pro' };
  },
  close: (id: string) => invoke<void>('probex_disconnect', { id }),
} as const satisfies Omit<Driver, 'autoConnect'>;

// ProbeX v2 ELECTRICAL preset codes. The firmware's mask selects the available subset.
export const levels = [3.3, 1.8, 5, 1.2, 2.5, null] as const;
export function presets(mask: number) {
  return levels.map((volts, id) => ({ id, volts })).filter(({ id }) => mask & (1 << id));
}

export interface ProbeSettings {
  electrical: {
    mask: number;
    preset: number;
    vref_mv: number | null;
    io_mv: number;
    matched: boolean;
    enabled: boolean;
  } | null;
  brightness: number | null;
  led: number | null;
}

export type Change = { preset: number } | { brightness: number };

export class ReadbackError extends Error {}

export function probeClient(id: string, send = invoke) {
  return {
    enterBootloader: () => send<void>('probex_uf2', { id }),
    async settings(change?: Change) {
      if (change && 'preset' in change) {
        const reconnect = await send<boolean>('probex_set_preset', { id, preset: change.preset });
        if (reconnect) await send('probex_hello', { id });
      } else if (change) {
        await send('probex_set_brightness', { id, percent: change.brightness });
      }
      const state = await send<ProbeSettings>('probex_settings', { id });
      if (
        change &&
        ('preset' in change
          ? state.electrical?.preset !== change.preset
          : state.brightness !== change.brightness)
      ) {
        throw new ReadbackError();
      }
      return state;
    },
  };
}
