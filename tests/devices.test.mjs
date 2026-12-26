import test from 'node:test';
import assert from 'node:assert/strict';
import { cherryClient } from '../src/backend/hslink_backend.ts';
import { DeviceManager } from '../src/devices/manager.ts';
import { probeClient, presets } from '../src/backend/probex.ts';

function driver(protocol, autoConnect, ids = ['one']) {
  const log = [];
  return {
    protocol,
    autoConnect,
    ids,
    log,
    async list() {
      return this.ids;
    },
    async open(id) {
      log.push('open ' + id);
      return { model: protocol, version: '1', serial: null };
    },
    async close(id) {
      log.push('close ' + id);
    },
  };
}

test('parallel discovery, repeated events and manual disconnect do not repeat HELLO', async () => {
  const a = driver('HID', false);
  const b = driver('Bulk', true);
  const manager = new DeviceManager([a, b]);
  await Promise.all([manager.refresh(), manager.refresh()]);
  assert.equal(manager.devices.length, 2);
  assert.equal(manager.active.protocol, 'Bulk');
  assert.deepEqual(a.log, ['open one', 'close one']);
  assert.deepEqual(b.log, ['open one']);
  await manager.select();
  await manager.refresh();
  assert.equal(manager.active, undefined);
  assert.deepEqual(b.log, ['open one', 'close one']);
  b.ids = [];
  await manager.refresh();
  b.ids = ['one'];
  await manager.refresh();
  assert.equal(manager.active.protocol, 'Bulk');
});

test('failed switches preserve the active handle and do not block retries', async () => {
  const a = driver('HID', false);
  const b = driver('Bulk', true);
  const manager = new DeviceManager([a, b]);
  await manager.refresh();
  const key = manager.devices[0].key;
  const open = a.open;
  a.open = async () => {
    throw new Error('occupied');
  };
  await assert.rejects(manager.select(key), /occupied/);
  assert.equal(manager.active.protocol, 'Bulk');
  a.open = open;
  await manager.select(key);
  assert.equal(manager.active.key, key);
  assert.equal(manager.busy, false);
  assert.deepEqual(b.log, ['open one', 'close one']);
  b.ids.push('two');
  await manager.refresh();
  assert.equal(manager.active.key, key);
  assert.deepEqual(b.log.slice(-2), ['open two', 'close two']);
});

test('a non-HSLink profile stays hidden until unplugged', async () => {
  const d = driver('Bulk', true);
  let attempts = 0;
  d.open = async () => {
    attempts++;
    return null;
  };
  const manager = new DeviceManager([d]);
  await manager.refresh();
  await manager.refresh();
  assert.equal(attempts, 1);
  assert.equal(manager.devices.length, 0);
  d.ids = [];
  await manager.refresh();
  d.ids = ['one'];
  await manager.refresh();
  assert.equal(attempts, 2);
});

test('a failed enumeration does not disconnect the active probe or mask other devices', async () => {
  const d = driver('Bulk', true);
  const a = driver('HID', false, []);
  const manager = new DeviceManager([a, d]);
  await manager.refresh();
  d.list = async () => {
    throw new Error('USB');
  };
  a.ids = ['two'];
  await manager.refresh();
  assert.equal(manager.devices.length, 2);
  assert.equal(manager.active.protocol, 'Bulk');
  assert.equal(manager.errors.length, 1);
});

test('preset choices follow firmware mask and readback follows requested reconnect', async () => {
  assert.deepEqual(
    presets(0x37).map((x) => x.volts),
    [3.3, 1.8, 5, 2.5, null],
  );
  assert.equal(presets(0).length, 0);
  const calls = [];
  const client = probeClient('usb', async (name, args) => {
    assert.equal(args.id, 'usb');
    calls.push(name);
    if (name === 'probex_set_preset') return args.preset === 5;
    return { electrical: { preset: 5 }, brightness: 3 };
  });
  await client.settings({ preset: 5 });
  assert.deepEqual(calls.splice(0), ['probex_set_preset', 'probex_hello', 'probex_settings']);
  await assert.rejects(client.settings({ preset: 1 }));
  assert.deepEqual(calls.splice(0), ['probex_set_preset', 'probex_settings']);
  await client.settings({ brightness: 3 });
  assert.deepEqual(calls.splice(0), ['probex_set_brightness', 'probex_settings']);
  await client.enterBootloader();
  assert.deepEqual(calls, ['probex_uf2']);
});

test('CherryDAP operations remain bound to their HID device and stop on rejection', async () => {
  const calls = [];
  const client = cherryClient('cherry-A', async (_, { id, message }) => {
    assert.equal(id, 'cherry-A');
    calls.push(message.name);
    return { status: 'failed', message: 'rejected' };
  });
  await assert.rejects(client.save('test', {}), /rejected/);
  assert.deepEqual(calls.splice(0), ['set_nickname']);
  await assert.rejects(client.writeBootloader(new Uint8Array(0)));
  assert.deepEqual(calls, []);
  await assert.rejects(client.writeBootloader(new Uint8Array(8)), /rejected/);
  assert.deepEqual(calls, ['erase_bl_b']);
});

test('CherryDAP block writes pad the last word and use correct offsets', async () => {
  const calls = [];
  const client = cherryClient('test', async (_, { message }) => {
    calls.push(message);
    return { status: 'success' };
  });
  await client.writeBootloader(new Uint8Array(513));
  assert.deepEqual(
    calls.map((m) => m.name),
    ['erase_bl_b', 'write_bl_b', 'write_bl_b', 'upgrade_bl'],
  );
  assert.equal(calls[1].addr, 0);
  assert.equal(calls[2].addr, 512);
  assert.equal(calls[2].len, 4);
  assert.equal(calls[3].len, 516);
});
