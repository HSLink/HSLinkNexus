<script setup lang="ts">
import { computed, ref, onUnmounted } from 'vue';
import { useI18n } from 'vue-i18n';
import { useDeviceStore } from '../stores/deviceStore';
import type { Device } from '../devices/manager';

const { t } = useI18n();
const store = useDeviceStore();
const cards = computed(() => store.manager.devices);
const show_alert = ref(false);
const alert_msg = ref('');
const alert_type = ref('');
let timer: ReturnType<typeof setTimeout>;

function notify(message: string, type: string) {
  clearTimeout(timer);
  alert_msg.value = message;
  alert_type.value = type;
  show_alert.value = true;
  timer = setTimeout(() => {
    show_alert.value = false;
  }, 3000);
}
onUnmounted(() => clearTimeout(timer));

async function select(device?: Device) {
  try {
    await store.select(device?.key);
    if (device && store.active?.key !== device.key) {
      notify(t('home.alert.info_fail'), 'error');
      return;
    }
    notify(t(device ? 'home.alert.connect_success' : 'home.alert.disconnect'), 'success');
  } catch (e) {
    notify(t('home.alert.connect_fail') + ' · ' + String(e), 'error');
  }
}

function deviceImage(model: string) {
  // Device models correspond to filenames under public/series.
  return '/series/' + encodeURIComponent(model.replace(/\s+/g, '-')) + '.png';
}

function fallbackImage(event: Event) {
  const image = event.target as HTMLImageElement;
  if (!image.src.endsWith('/HSLink.svg')) image.src = '/HSLink.svg';
}
</script>

<template>
  <div class="min-h-screen p-6">
    <div v-if="store.manager.errors.length" class="alert alert-warning mb-4" role="alert">
      {{ t('home.alert.connect_fail') }} · {{ store.manager.errors.join(' · ') }}
    </div>
    <!-- 无设备时的居中提示 -->
    <div v-if="cards.length === 0" class="flex items-center justify-center h-[80vh]">
      <div class="bg-base-200 bg-opacity-80 rounded-xl p-10 shadow-lg text-center max-w-lg">
        <span class="material-icons text-8xl text-primary mb-4">sensors_off</span>
        <h2 class="text-2xl font-semibold mb-2">{{ t('home.no_device') }}</h2>
        <p class="text-lg mb-6 text-base-content opacity-80">{{ t('home.connect_prompt') }}</p>
        <button @click="store.refresh()" :disabled="store.manager.busy" class="btn btn-primary">
          <span class="material-icons mr-2">refresh</span>
          {{ t('home.refresh') }}
        </button>
      </div>
    </div>

    <!-- 设备列表标题 -->
    <div v-if="cards.length > 0" class="mb-6 flex items-center justify-between">
      <h2 class="text-2xl font-bold">{{ t('home.my_devices') }}</h2>
      <div class="flex items-center space-x-2">
        <button @click="store.refresh()" :disabled="store.manager.busy" class="btn btn-primary">
          <span class="material-icons mr-2">refresh</span>
          {{ t('home.refresh') }}
        </button>
      </div>
    </div>

    <!-- 设备卡片布局 -->
    <div v-if="cards.length > 0" class="flex flex-wrap justify-center -mx-3">
      <!-- 设备卡片 -->
      <div
        v-for="device in cards"
        :key="device.key"
        class="px-3 w-full sm:w-4/5 md:w-2/3 lg:w-1/2 xl:w-2/5 mb-6"
      >
        <div
          class="h-full flex flex-col bg-base-100 rounded-xl shadow-lg overflow-hidden transform hover:scale-[1.02] transition-transform"
          :class="{ 'ring-2 ring-primary': device.key === store.active?.key }"
        >
          <!-- 卡片头部：设备名称和连接状态 -->
          <div class="px-6 py-5 bg-base-200 flex items-center justify-between">
            <h3 class="text-xl font-bold truncate">
              {{ device.info?.nickname || device.info?.model || device.id }}
            </h3>
            <span class="badge badge-outline mx-2">{{ device.protocol }}</span>
            <span v-if="device.key === store.active?.key" class="badge badge-success">{{
              t('home.connected')
            }}</span>
            <span v-else class="badge badge-outline">{{ t('home.disconnected') }}</span>
          </div>

          <!-- 设备信息部分 -->
          <div class="p-6 flex-grow flex flex-col">
            <p v-if="device.error" class="text-error">
              {{ t('home.alert.connect_fail') }} · {{ device.error }}
            </p>
            <div v-else-if="device.info" class="flex-grow flex flex-col">
              <div class="grid grid-cols-2 gap-y-3 gap-x-4 mb-4">
                <div>
                  <p class="text-sm opacity-70">{{ t('home.hardware_version') }}</p>
                  <p class="font-medium text-primary">
                    {{ device.info.hardware || t('home.unknown') }}
                  </p>
                </div>
                <div>
                  <p class="text-sm opacity-70">{{ t('home.software_version') }}</p>
                  <p class="font-medium text-primary">
                    {{ device.info.version || t('home.unknown') }}
                  </p>
                </div>
                <div v-if="device.info.bootloader !== undefined">
                  <p class="text-sm opacity-70">{{ t('home.bootloader_version') }}</p>
                  <p class="font-medium text-primary">
                    {{ device.info.bootloader || t('home.unknown') }}
                  </p>
                </div>
                <div>
                  <p class="text-sm opacity-70">{{ t('home.device_model') }}</p>
                  <p class="font-medium text-primary">
                    {{ device.info.model || t('home.unknown') }}
                  </p>
                </div>
              </div>

              <!-- 设备昵称和序列号 (可复制) -->
              <div class="mb-4 allow-select">
                <div v-if="device.info.nickname !== undefined" class="mb-2">
                  <p class="text-sm opacity-70">{{ t('home.device_nickname') }}</p>
                  <p class="font-medium text-primary break-words">
                    {{ device.info.nickname || t('home.unnamed') }}
                  </p>
                </div>
                <div>
                  <p class="text-sm opacity-70">
                    {{ device.info.serial ? t('device_info.sn') : 'USB' }}
                  </p>
                  <p class="font-medium text-primary break-words">
                    {{ device.info.serial || device.id }}
                  </p>
                </div>
              </div>

              <!-- 设备图片 -->
              <div class="flex justify-center mt-2 flex-grow">
                <img
                  :src="deviceImage(device.info.model)"
                  @error="fallbackImage"
                  :alt="device.info.model"
                  class="max-h-36 object-contain"
                />
              </div>
            </div>

            <!-- 操作按钮 -->
            <div class="flex flex-wrap justify-center gap-2 mt-4">
              <button
                v-if="device.key === store.active?.key"
                class="btn btn-sm btn-outline min-w-[80px]"
                @click="select()"
                :disabled="store.manager.busy"
              >
                {{ t('home.disconnect') }}
              </button>
              <button
                v-else
                class="btn btn-sm btn-primary min-w-[80px]"
                @click="select(device)"
                :disabled="store.manager.busy"
              >
                {{ t('home.connect') }}
              </button>

              <router-link
                v-if="device.key === store.active?.key"
                to="/device_setting"
                class="btn btn-sm btn-primary min-w-[80px]"
              >
                <span class="material-icons mr-1 text-sm">settings</span>
                {{ t('home.settings') }}
              </router-link>
              <button v-else class="btn btn-sm btn-disabled min-w-[80px]" disabled>
                <span class="material-icons mr-1 text-sm">settings</span>
                {{ t('home.settings') }}
              </button>

              <router-link
                v-if="device.key === store.active?.key"
                to="/device_upgrade"
                class="btn btn-sm btn-secondary min-w-[80px]"
              >
                <span class="material-icons mr-1 text-sm">update</span>
                {{ t('home.upgrade') }}
              </router-link>
              <button v-else class="btn btn-sm btn-disabled min-w-[80px]" disabled>
                <span class="material-icons mr-1 text-sm">update</span>
                {{ t('home.upgrade') }}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>

  <!-- 提示框 -->
  <transition
    enter-active-class="transition duration-300 ease-out"
    enter-from-class="transform translate-x-full opacity-0"
    enter-to-class="transform translate-x-0 opacity-100"
    leave-active-class="transition duration-200 ease-in"
    leave-from-class="transform translate-x-0 opacity-100"
    leave-to-class="transform translate-x-full opacity-0"
  >
    <div
      v-if="show_alert"
      class="fixed top-4 right-4 p-4 rounded-lg shadow-lg flex items-center text-white"
      :class="{
        'bg-success': alert_type === 'success',
        'bg-error': alert_type === 'error',
        'bg-warning': alert_type === 'warning',
      }"
    >
      <span class="mr-2">
        <span class="material-icons" v-if="alert_type === 'success'">check_circle</span>
        <span class="material-icons" v-else-if="alert_type === 'warning'">warning</span>
        <span class="material-icons" v-else>error</span>
      </span>
      <span>{{ alert_msg }}</span>
    </div>
  </transition>
</template>

<style scoped>
.transform {
  transform: translateX(0);
}

.translate-x-full {
  transform: translateX(100%);
}

.opacity-0 {
  opacity: 0;
}

.opacity-100 {
  opacity: 1;
}

.transition {
  transition-property: transform, opacity;
  transition-timing-function: cubic-bezier(0.4, 0, 0.2, 1);
}

.duration-200 {
  transition-duration: 200ms;
}

.duration-300 {
  transition-duration: 300ms;
}

.ease-in {
  transition-timing-function: cubic-bezier(0.4, 0, 1, 1);
}

.ease-out {
  transition-timing-function: cubic-bezier(0, 0, 0.2, 1);
}

/* 禁止设备卡片中的文本选择，但允许特定区域可选择 */
.bg-base-100 {
  user-select: none;
  -webkit-user-select: none;
  -moz-user-select: none;
  -ms-user-select: none;
}

/* 允许设备昵称和序列号区域可选择 */
.allow-select {
  user-select: text;
  -webkit-user-select: text;
  -moz-user-select: text;
  -ms-user-select: text;
}

/* 禁止设备卡片中的图片被拖拽和选择 */
.bg-base-100 img {
  pointer-events: none; /* 防止鼠标交互 */
  -webkit-user-drag: none; /* 防止拖拽 */
  user-select: none; /* 防止选择 */
  -webkit-user-select: none;
  -moz-user-select: none;
  -ms-user-select: none;
}
</style>
