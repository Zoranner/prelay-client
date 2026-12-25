<script setup lang="ts">
defineOptions({ name: "DashboardShell" });

import { Avatar, Icon, Sidebar, SidebarItem } from "@stellar/ui";
import DashboardStatusbar from "~/components/dashboard/frame/Statusbar.vue";
import { identityAvatarSrc } from "~/utils/ui/avatar";
import type { BootstrapState } from "~/types/relay";
import { useRelayStore } from "~/stores/relay";

defineProps<{
  relayUrl: string | null;
}>();

const route = useRoute();
const router = useRouter();
const { invokeCommand } = useRelayCommand();
const { bootstrap, setBootstrap } = useRelayStore();
const extensionSyncing = useExtensionCatalog().syncing;
const navigation = [
  { label: "仪表盘", path: "/", icon: "ph:squares-four" },
  { label: "模型", path: "/models", icon: "ph:cube" },
  { label: "供应商", path: "/providers", icon: "ph:buildings" },
  { label: "接入点", path: "/endpoints", icon: "ph:door-open" },
  { label: "智能体", path: "/agents", icon: "ph:robot" },
  { label: "扩展", path: "/extensions", icon: "ph:storefront" },
  { label: "活动", path: "/stats", icon: "ph:chart-line-up" },
];
const displayName = computed(() => bootstrap.value?.display_name ?? "当前用户");
const avatarSrc = computed(() =>
  identityAvatarSrc(bootstrap.value?.identity_id ?? "current-user"),
);
// 点击即高亮，不等页面挂载完成；导航落定或失败后交还给真实路由。
const pendingPath = ref<string | null>(null);
const activePath = computed(() => pendingPath.value ?? route.path);
const stopAfterEach = router.afterEach(() => {
  pendingPath.value = null;
});
const removeErrorHandler = router.onError(() => {
  pendingPath.value = null;
});

onBeforeUnmount(() => {
  stopAfterEach();
  removeErrorHandler();
});

onMounted(async () => {
  if (bootstrap.value) return;
  try {
    setBootstrap(await invokeCommand<BootstrapState>("bootstrap"));
  } catch {
    // The command composable exposes the management API error.
  }
});
</script>

<template>
  <div class="dashboard-shell">
    <div class="dashboard-body">
      <Sidebar variant="rail" :show-header="false">
        <SidebarItem
          v-for="item in navigation"
          :key="item.path"
          class="dashboard-nav-link"
          :active="activePath === item.path"
          :icon="item.icon"
          :label="item.label"
          :to="item.path"
          @click="pendingPath = item.path"
        >
          <template
            v-if="item.path === '/extensions' && extensionSyncing"
            #badge
          >
            <Icon
              class="dashboard-nav-sync"
              icon="ph:circle-notch"
              size="16"
              role="img"
              aria-label="正在同步扩展"
            />
          </template>
        </SidebarItem>
        <template #footer>
          <div class="dashboard-user" :title="displayName">
            <Avatar
              :src="avatarSrc"
              :alt="displayName"
              size="large"
              shape="circle"
            />
            <span>{{ displayName }}</span>
          </div>
        </template>
      </Sidebar>

      <main class="dashboard-main">
        <slot />
      </main>
    </div>
    <DashboardStatusbar :relay-url="relayUrl" />
  </div>
</template>

<style scoped>
.dashboard-shell {
  display: grid;
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  grid-template-rows: minmax(0, 1fr) var(--pr-statusbar-height);
  background: var(--st-bg-panel);
  color: var(--st-text-primary);
}

.dashboard-body {
  display: grid;
  min-width: 0;
  min-height: 0;
  grid-template-columns: auto minmax(0, 1fr);
}

.dashboard-main {
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background: var(--st-bg-base);
}

.dashboard-user {
  display: grid;
  width: 100%;
  justify-items: center;
  gap: 4px;
  padding: var(--spacing-sm) 2px var(--spacing-md);
  color: var(--st-text-secondary);
  font-size: 11px;
}

.dashboard-user span {
  width: 100%;
  overflow: hidden;
  text-align: center;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* 导航项根节点是 relative，同步指示贴在选中区域右上角靠里一点，不依赖图标尺寸与排版。 */
.dashboard-nav-sync {
  position: absolute;
  top: 6px;
  right: 6px;
  color: var(--st-text-secondary);
  animation: dashboard-nav-spin 800ms linear infinite;
}

/* 选中态的背景渐变不可插值，阴影和文字却会走组件库的 150ms 过渡，造成两段切换。 */
.dashboard-nav-link {
  transition: none;
}

@keyframes dashboard-nav-spin {
  to {
    transform: rotate(360deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .dashboard-nav-sync {
    animation: none;
  }
}
</style>
