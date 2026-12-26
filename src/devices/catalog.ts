import { defineAsyncComponent, type Component } from 'vue';
import { cherry } from '../backend/hslink_backend';
import { probex } from '../backend/probex';
import type { Driver } from './manager';

interface Page {
  component: Component;
  props?: Record<string, unknown>;
  keepOnDisconnect?: boolean;
}

interface Registration {
  driver: Driver;
  settings: Page;
  upgrade: Page;
}

const probePage = defineAsyncComponent(() => import('../pages/ProbeX.vue'));

export const catalog: Registration[] = [
  {
    driver: { ...cherry, autoConnect: false },
    settings: { component: defineAsyncComponent(() => import('../pages/DeviceSetting.vue')) },
    // The HID connection disappears when CherryUF2 takes over.
    upgrade: {
      component: defineAsyncComponent(() => import('../pages/DeviceUpgrade.vue')),
      keepOnDisconnect: true,
    },
  },
  {
    driver: { ...probex, autoConnect: true },
    settings: { component: probePage, props: { upgrade: false } },
    upgrade: { component: probePage, props: { upgrade: true } },
  },
];
