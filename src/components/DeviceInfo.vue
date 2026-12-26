<script setup lang="ts">
import { useDeviceStore } from '../stores/deviceStore';
const store = useDeviceStore();
</script>

<template>
  <div v-if="store.active" class="grid gap-4 text-sm font-bold text-orange-500">
    {{ $t('device_info.device_connected') }}<br />
    {{ $t('device_info.model') }}: {{ store.active.info?.model }}
  </div>
  <div v-else class="text-sm font-bold text-blue-500">
    {{ $t('device_info.device_disconnected') }}
  </div>
</template>
