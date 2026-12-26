<script setup lang="ts">
import type { Device } from '../devices/manager';
import { computed, onMounted, ref } from 'vue';
import {
  probeClient,
  presets,
  levels,
  ReadbackError,
  type Change,
  type ProbeSettings,
} from '../backend/probex';
import { useI18n } from 'vue-i18n';

const props = defineProps<{ upgrade: boolean; device: Device }>();
const device = props.device;
const client = probeClient(device.id);
const { t } = useI18n();
const state = ref<ProbeSettings>();
const electrical = computed(() => state.value?.electrical);
const available = computed(() => presets(electrical.value?.mask ?? 0));
function level(volts: number | null | undefined) {
  if (volts === undefined) return t('home.unknown');
  return volts === null ? t('probex.auto') : volts.toFixed(1) + ' V';
}
const brightness = ref(0);
const preset = ref(0);
const pending = ref(false);
const error = ref('');
const sent = ref(false);

function voltage(mv: number | null) {
  return mv === null ? t('probex.invalid') : (mv / 1000).toFixed(3) + ' V';
}

async function run(change?: Change) {
  if (pending.value) return;
  pending.value = true;
  error.value = '';
  try {
    if (props.upgrade) {
      await client.enterBootloader();
      sent.value = true;
    } else {
      state.value = await client.settings(change);
      preset.value = state.value.electrical?.preset ?? 0;
      brightness.value = state.value.brightness ?? 0;
    }
  } catch (e) {
    error.value =
      e instanceof ReadbackError
        ? t('probex.verify')
        : String(e) === 'ProbeX busy'
          ? t('probex.busy')
          : String(e);
  } finally {
    pending.value = false;
  }
}
onMounted(() => {
  if (!props.upgrade) void run();
});
</script>

<template>
  <div class="min-h-screen p-6 bg-base-200">
    <div class="max-w-4xl mx-auto space-y-5">
      <div class="flex justify-between items-center gap-3">
        <div>
          <h2 class="text-2xl font-bold">
            {{ t(upgrade ? 'device_upgrade.title' : 'device_setting.title') }}
          </h2>
          <p class="mt-1 opacity-70 allow-select">
            {{ device.info?.model }} {{ device.info?.version }} ·
            {{ device.info?.serial || device.id }}
          </p>
        </div>
        <button v-if="!upgrade" class="btn btn-outline btn-sm" :disabled="pending" @click="run()">
          <span class="material-icons text-lg">refresh</span>{{ t('probex.refresh') }}
        </button>
      </div>
      <div v-if="error" class="alert alert-error" role="alert">{{ error }}</div>
      <div v-if="upgrade" class="card bg-base-100 shadow">
        <div class="card-body items-start">
          <h3 class="card-title">CherryUF2</h3>
          <p class="mb-3">{{ t('probex.uf2Hint') }}</p>
          <button class="btn btn-primary" :disabled="pending || sent" @click="run()">
            {{ t(sent ? 'probex.restarting' : 'probex.enter') }}
          </button>
        </div>
      </div>
      <div v-else-if="pending && !state" class="loading loading-spinner text-primary"></div>
      <template v-else-if="state">
        <section v-if="electrical" class="card bg-base-100 shadow">
          <div class="card-body gap-4">
            <h3 class="card-title">{{ t('probex.electrical') }}</h3>
            <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
              <div
                v-for="(value, label) in {
                  VTref: voltage(electrical.vref_mv),
                  'I/O': voltage(electrical.io_mv),
                  [t('probex.match')]: t(electrical.matched ? 'probex.yes' : 'probex.no'),
                  [t('probex.port')]: t(electrical.enabled ? 'probex.on' : 'probex.off'),
                }"
                :key="label"
              >
                <p class="text-sm opacity-70">{{ label }}</p>
                <p class="text-lg font-semibold">{{ value }}</p>
              </div>
            </div>
            <div class="flex items-center gap-3 flex-wrap">
              <label for="preset">{{ t('probex.level') }}</label>
              <template v-if="available.length">
                <select
                  id="preset"
                  v-model="preset"
                  class="select select-bordered"
                  :disabled="pending"
                >
                  <option v-for="option in available" :key="option.id" :value="option.id">
                    {{ level(option.volts) }}
                  </option>
                </select>
                <button
                  class="btn btn-primary"
                  :disabled="pending || preset === electrical.preset"
                  @click="run({ preset })"
                >
                  {{ t('probex.apply') }}
                </button>
              </template>
              <span v-else>{{ level(levels[electrical.preset]) }}</span>
            </div>
            <p v-if="available.length" class="text-sm opacity-70">{{ t('probex.levelHint') }}</p>
          </div>
        </section>
        <section
          v-if="state.led !== null || state.brightness !== null"
          class="card bg-base-100 shadow"
        >
          <div class="card-body gap-4">
            <h3 class="card-title">
              {{ t('device_setting.led_settings') }}
              <span v-if="state.led !== null" class="badge badge-outline">{{
                t('probex.led' + state.led)
              }}</span>
            </h3>
            <div v-if="state.brightness !== null" class="flex items-center gap-4">
              <label for="brightness">{{ t('device_setting.led_brightness') }}</label>
              <input
                id="brightness"
                v-model.number="brightness"
                type="range"
                min="0"
                max="100"
                class="range range-primary flex-1"
                :disabled="pending"
              />
              <span class="tabular-nums w-12">{{ brightness }}%</span>
              <button
                class="btn btn-primary"
                :disabled="pending || brightness === state.brightness"
                @click="run({ brightness })"
              >
                {{ t('probex.apply') }}
              </button>
            </div>
          </div>
        </section>
        <p v-if="!electrical && state.led === null && state.brightness === null">
          {{ t('probex.empty') }}
        </p>
      </template>
    </div>
  </div>
</template>
