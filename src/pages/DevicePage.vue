<script setup lang="ts">
import { computed, watch } from 'vue';
import { useRouter } from 'vue-router';
import { useDeviceStore } from '../stores/deviceStore';
import { catalog } from '../devices/catalog';

const props = defineProps<{ upgrade: boolean }>();
const store = useDeviceStore();
const router = useRouter();
// Pin this page to the device that opened it, even during a hotplug event.
const device = store.active;
const entry = catalog.find(({ driver }) => driver.protocol === device?.protocol);
const page = computed(() => (props.upgrade ? entry?.upgrade : entry?.settings));

watch(
  () => store.active?.key,
  (key) => {
    if (key === device?.key && page.value) return;
    if (!key && page.value?.keepOnDisconnect) return;
    void router.replace({ name: 'Home' });
  },
  { immediate: true },
);
</script>

<template>
  <component
    v-if="device && page"
    :is="page.component"
    :key="String(upgrade)"
    :device="device"
    v-bind="page.props"
  />
</template>
