import { computed, reactive } from 'vue';
import { defineStore } from 'pinia';
import { DeviceManager } from '../devices/manager';
import { catalog } from '../devices/catalog';

export const useDeviceStore = defineStore('device', () => {
  const manager = reactive(new DeviceManager(catalog.map((entry) => entry.driver)));
  const active = computed(() => manager.active);
  const connected = computed(() => !!active.value);
  return {
    manager,
    active,
    connected,
    refresh: () => manager.refresh(),
    select: (key?: string) => manager.select(key),
  };
});
