<script setup lang="ts">
import type { Device } from '../devices/manager';
import { hslink_find_bl } from '../backend/find_bl.ts';
import { cherryClient } from '../backend/hslink_backend.ts';
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { storeToRefs } from 'pinia';
import { useDeviceStore } from '../stores/deviceStore.ts';
import * as dialog from '@tauri-apps/plugin-dialog';
import * as shell from '@tauri-apps/plugin-shell';
import * as fs from '@tauri-apps/plugin-fs';
import { copy_file } from '../backend/copy_file.ts';
import { join } from '@tauri-apps/api/path';

const deviceStore = useDeviceStore();
const { connected } = storeToRefs(deviceStore);

const { device } = defineProps<{ device: Device }>();
const client = cherryClient(device.id);
const sw_ver = device.info?.version;
const bl_ver = device.info?.bootloader;
const error = ref('');

const AppFwPath = ref('');
const BootloaderFwPath = ref('');
const bootloaderPath = ref<string | null>(null);

async function EntryBL() {
  try {
    await client.enterBootloader();
  } catch (e) {
    error.value = String(e);
  }
}

async function SelectAppFw() {
  const file_path = await dialog.open({
    multiple: false,
    directory: false,
    filters: [
      {
        name: 'App',
        extensions: ['uf2'],
      },
    ],
  });
  console.log(file_path);
  if (file_path === null) {
    return;
  }
  AppFwPath.value = file_path;
}

async function SelectBootloaderFw() {
  const file_path = await dialog.open({
    multiple: false,
    directory: false,
    filters: [
      {
        name: 'Bootloader',
        extensions: ['bin'],
      },
    ],
  });
  console.log(file_path);
  if (file_path === null) {
    return;
  }
  BootloaderFwPath.value = file_path;
}

async function DownloadFw() {
  await shell.open('https://github.com/cherry-embedded/CherryDAP/releases');
}

async function UpgradeApp() {
  if (!bootloaderPath.value || !AppFwPath.value.endsWith('.uf2')) {
    console.log('file not uf2');
    return;
  }
  try {
    await copy_file(AppFwPath.value, await join(bootloaderPath.value, 'HSLink-Pro.uf2'));
  } catch (e) {
    error.value = String(e);
  }
}

const writing = ref(false);
async function UpgradeBootloader() {
  if (writing.value || !BootloaderFwPath.value) return;
  error.value = '';
  writing.value = true;
  try {
    const file = await fs.readFile(BootloaderFwPath.value);
    await client.writeBootloader(file);
  } catch (e) {
    error.value = String(e);
  } finally {
    writing.value = false;
  }
}

const inBootloader = computed(() => !!bootloaderPath.value);
let probe_tmr: ReturnType<typeof setInterval>;

async function probe_bl() {
  bootloaderPath.value = await hslink_find_bl();
}

onMounted(() => {
  probe_tmr = setInterval(probe_bl, 1000);
  probe_bl();
});

onUnmounted(() => {
  clearInterval(probe_tmr);
});

// 检查App版本是否满足升级Bootloader的最低要求(2.4.0)
const isAppVersionSupported = computed(() => {
  if (!sw_ver) return false;

  const versionParts = sw_ver.split('.').map(Number);
  const minVersion = [2, 4, 0];

  for (let i = 0; i < 3; i++) {
    const current = versionParts[i] || 0;
    if (current > minVersion[i]) return true;
    if (current < minVersion[i]) return false;
  }

  return true;
});
</script>

<template>
  <div class="flex flex-col h-screen bg-gray-100 dark:bg-gray-800 p-6">
    <!-- Header Section -->
    <div class="mb-6">
      <h2 class="text-3xl font-extrabold">{{ $t('device_upgrade.title') }}</h2>
    </div>

    <!-- 未连接设备时的提示 -->
    <div v-if="error" class="alert alert-error">{{ error }}</div>
    <div v-if="!connected && !inBootloader" class="flex items-center justify-center h-[70vh]">
      <div class="bg-base-200 bg-opacity-80 rounded-xl p-10 shadow-lg text-center max-w-lg">
        <span class="material-icons text-8xl text-primary mb-4">link_off</span>
        <h2 class="text-2xl font-semibold mb-2">{{ $t('device_upgrade.not_connected') }}</h2>
        <p class="text-lg mb-6 text-base-content opacity-80">
          {{ $t('device_upgrade.connect_prompt') }}
        </p>
        <router-link to="/" class="btn btn-primary">
          <span class="material-icons mr-2">home</span>
          {{ $t('device_upgrade.back_to_home') }}
        </router-link>
      </div>
    </div>

    <!-- 已连接设备时显示升级选项 -->
    <template v-else>
      <!-- Content Section -->
      <div
        class="flex flex-col lg:flex-row bg-white dark:bg-gray-700 shadow-md rounded-lg p-6 mb-4"
      >
        <!-- Left Column -->
        <div class="lg:w-1/3 space-y-4">
          <div class="space-y-2">
            <h3 class="text-xl font-semibold">{{ $t('device_upgrade.bootloader.title') }}</h3>
          </div>
          <div class="space-y-2">
            <p class="text-lg">
              {{ $t('device_upgrade.bootloader.current_version') }}: {{ bl_ver }}
            </p>
          </div>
        </div>

        <!-- Right Column -->
        <div class="lg:w-2/3 space-y-4">
          <div class="space-y-2">
            <div v-if="connected">
              <input
                type="text"
                :placeholder="$t('device_upgrade.bootloader.firmware_path')"
                class="input input-bordered w-2/3"
                v-model="BootloaderFwPath"
              />
              <button class="btn btn-primary w-1/3" @click="SelectBootloaderFw">
                {{ $t('device_upgrade.bootloader.select_firmware') }}
              </button>
              <button
                class="btn btn-primary w-full mt-4"
                :disabled="writing || !BootloaderFwPath || !isAppVersionSupported"
                @click="UpgradeBootloader"
              >
                {{ $t('device_upgrade.bootloader.upgrade') }}
              </button>
              <div v-if="!isAppVersionSupported" class="text-red-500 mt-2">
                {{ $t('device_upgrade.bootloader.version_required') }}
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Content Section -->
      <div
        class="flex flex-col lg:flex-row bg-white dark:bg-gray-700 shadow-md rounded-lg p-6 mb-4"
      >
        <!-- Left Column -->
        <div class="lg:w-1/3 space-y-4">
          <div class="space-y-2">
            <h3 class="text-xl font-semibold">{{ $t('device_upgrade.app.title') }}</h3>
          </div>
          <div class="space-y-2">
            <p class="text-lg">{{ $t('device_upgrade.app.current_version') }} {{ sw_ver }}</p>
          </div>
        </div>

        <!-- Right Column -->
        <div class="lg:w-2/3 space-y-4">
          <div class="space-y-2">
            <div v-if="connected">
              <button class="btn btn-primary w-full mt-4" @click="EntryBL">
                {{ $t('device_upgrade.app.enter_bootloader') }}
              </button>
            </div>
            <div v-else-if="inBootloader">
              <div class="mb-4 flex items-center gap-4">
                <input
                  type="text"
                  :placeholder="$t('device_upgrade.app.firmware_path')"
                  class="input input-bordered w-2/3"
                  v-model="AppFwPath"
                />
                <button class="btn btn-primary w-1/3" @click="SelectAppFw">
                  {{ $t('device_upgrade.app.select_firmware') }}
                </button>
              </div>
              <button class="btn btn-primary w-full mt-4" @click="UpgradeApp">
                {{ $t('device_upgrade.app.upgrade') }}
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Content Section -->
      <div
        class="flex flex-col lg:flex-row bg-white dark:bg-gray-700 shadow-md rounded-lg p-6 mb-4"
      >
        <!-- Left Column -->
        <div class="lg:w-1/3 space-y-4">
          <div class="space-y-2">
            <h3 class="text-xl font-semibold">{{ $t('device_upgrade.download.title') }}</h3>
          </div>
        </div>

        <!-- Right Column -->
        <div class="lg:w-2/3 space-y-4">
          <div class="space-y-2">
            <button class="btn btn-primary w-full mt-4" @click="DownloadFw">
              {{ $t('device_upgrade.download.download_button') }}
            </button>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped></style>
