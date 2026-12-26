import { Base64 } from 'js-base64';
import { CRC32 } from '../utils/crc32.ts';
import { invoke } from '@tauri-apps/api/core';
import type { Driver, Identity } from '../devices/manager';

export const cherry = {
  protocol: 'CherryDAP',
  list: () => invoke<string[]>('hslink_list_device'),
  open: (id: string) => invoke<Identity>('hslink_open_device', { id }),
  close: (id: string) => invoke<void>('hslink_close_device', { id }),
} as const satisfies Omit<Driver, 'autoConnect'>;

type Message = { name: string; [field: string]: unknown };
interface Reply {
  status: string;
  message?: string;
}
export interface CherrySettings {
  boost: boolean;
  swd_port_mode: string;
  jtag_port_mode: string;
  jtag_20pin_compatible: boolean;
  power: { power_on: boolean; port_on: boolean; vref: number };
  reset: string[];
  led: boolean;
  led_brightness: number;
  webusb_popup: boolean;
}

// CherryDAP HID block size and flash word alignment.
const BLOCK_BYTES = 512;
const WORD_BYTES = 4;

// Bind the whole operation to the original HID device, including multi-block writes.
export function cherryClient(id: string, send = invoke) {
  const write = (message: Message) => send<void>('hslink_write', { id, message });
  function request<T = Reply>(message: Message) {
    return send<T>('hslink_write_wait_rsp', { id, message });
  }
  async function update(message: Message) {
    const reply = await request(message);
    if (reply.status !== 'success') throw new Error(reply.message || reply.status);
  }
  return {
    async writeBootloader(source: Uint8Array) {
      if (!source.byteLength) throw new Error('Empty firmware image');
      const file = new Uint8Array(Math.ceil(source.length / WORD_BYTES) * WORD_BYTES);
      file.set(source);
      const crc = CRC32(file, file.length);
      await update({ name: 'erase_bl_b' });
      for (let addr = 0; addr < file.length; addr += BLOCK_BYTES) {
        const block = file.subarray(addr, addr + BLOCK_BYTES);
        await update({
          name: 'write_bl_b',
          addr,
          len: block.length,
          data: Base64.fromUint8Array(block),
        });
      }
      // On success the firmware resets before it can send a HID response.
      await write({ name: 'upgrade_bl', len: file.length, crc: '0x' + crc.toString(16) });
    },
    enterBootloader: () => write({ name: 'entry_hslink_bl' }),
    async read() {
      const settings = await request<CherrySettings>({ name: 'get_setting' });
      if (!settings?.power || !Array.isArray(settings.reset))
        throw new Error('Invalid CherryDAP settings');
      // Older CherryDAP versions omit these fields.
      settings.jtag_20pin_compatible ??= false;
      settings.webusb_popup ??= true;
      return settings;
    },
    async save(nickname: string, data: CherrySettings) {
      await update({ name: 'set_nickname', nickname });
      await update({ name: 'settings', data });
    },
  };
}
