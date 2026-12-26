// Drivers expose operations on one transport. No USB addresses or wire formats
// are interpreted here. A null identity is a different board sharing a VID/PID.
export interface Identity {
  model: string;
  serial: string | null;
  version: string;
  hardware?: string | null;
  nickname?: string;
  bootloader?: string;
}

export interface Driver {
  readonly protocol: string;
  readonly autoConnect: boolean;
  list(): Promise<string[]>;
  open(id: string): Promise<Identity | null>;
  close(id: string): Promise<void>;
}

export interface Device {
  key: string;
  protocol: string;
  id: string;
  info?: Identity;
  error?: string;
}

// Serializing lifecycle operations prevents overlapping hotplug and manual
// refreshes from opening the same interface or issuing two HELLOs.
export class DeviceManager {
  devices: Device[] = [];
  active?: Device;
  errors: string[] = [];
  busy = false;
  private ignored = new Set<string>();
  private queue = Promise.resolve();
  private drivers: Driver[];

  constructor(drivers: Driver[]) {
    this.drivers = drivers;
  }

  private enqueue(action: () => Promise<void>) {
    this.busy = true;
    const next = this.queue.then(action);
    this.queue = next.catch(() => {});
    const tail = this.queue;
    return next.finally(() => {
      if (tail === this.queue) this.busy = false;
    });
  }

  private driver(device: Device) {
    const driver = this.drivers.find((d) => d.protocol === device.protocol);
    if (!driver) throw new Error(device.protocol);
    return driver;
  }

  private async release() {
    if (!this.active) return;
    await this.driver(this.active).close(this.active.id);
    this.active = undefined;
  }

  private async inspect(device: Device, select: boolean) {
    const driver = this.driver(device);
    const info = await driver.open(device.id);
    if (!info) {
      this.ignored.add(device.key);
      return;
    }
    device.info = info;
    device.error = undefined;
    if (!select) {
      await driver.close(device.id);
      return;
    }
    // A failed open must leave the previous device usable.
    try {
      await this.release();
      this.active = device;
    } catch (error) {
      await driver.close(device.id);
      throw error;
    }
  }

  refresh() {
    return this.enqueue(async () => {
      const lists = await Promise.allSettled(this.drivers.map((d) => d.list()));
      const found: Device[] = [];
      const errors: string[] = [];
      const present = new Set<string>();
      for (const [index, result] of lists.entries()) {
        const { protocol } = this.drivers[index];
        if (result.status === 'rejected') {
          // An enumeration failure is not evidence that an interface was unplugged.
          errors.push(protocol + ' · ' + result.reason);
          found.push(...this.devices.filter((d) => d.protocol === protocol));
          continue;
        }
        for (const id of new Set(result.value)) {
          const key = protocol + ':' + id;
          present.add(key);
          if (this.ignored.has(key)) continue;
          found.push(this.devices.find((d) => d.key === key) ?? { key, id, protocol });
        }
      }
      for (const key of this.ignored) if (!present.has(key)) this.ignored.delete(key);
      if (this.active && !found.some((d) => d.key === this.active?.key)) await this.release();
      for (const device of found) {
        // Existing cards include devices explicitly disconnected by the user.
        if (device.info || !present.has(device.key)) continue;
        try {
          await this.inspect(device, !this.active && this.driver(device).autoConnect);
        } catch (e) {
          device.error = String(e);
        }
      }
      this.devices = found.filter((d) => !this.ignored.has(d.key));
      this.errors = errors;
    });
  }

  select(key?: string) {
    return this.enqueue(async () => {
      if (!key) return this.release();
      if (key === this.active?.key) return;
      const device = this.devices.find((d) => d.key === key);
      if (!device) return;
      await this.inspect(device, true);
      if (this.ignored.has(key)) this.devices = this.devices.filter((d) => d.key !== key);
    });
  }
}
