import { createRouter, createWebHistory } from 'vue-router';
import About from './pages/About.vue';
import DevicePage from './pages/DevicePage.vue';
import Flash from './pages/Flash.vue';
import Setting from './pages/Setting.vue';
import Home from './pages/Home.vue';

const routes = [
  { path: '/', redirect: '/home' },
  { path: '/home', name: 'Home', component: Home },
  {
    path: '/device_setting',
    name: 'DeviceSetting',
    component: DevicePage,
    props: { upgrade: false },
  },
  {
    path: '/device_upgrade',
    name: 'DeviceUpgrade',
    component: DevicePage,
    props: { upgrade: true },
  },
  { path: '/flash', name: 'Flash', component: Flash },
  { path: '/setting', name: 'Setting', component: Setting },
  { path: '/about', name: 'About', component: About },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

export default router;
