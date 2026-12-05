<script setup lang="ts">
defineOptions({ name: "ProviderProtocolBadge" });

import { Icon } from "@stellar/ui";
import openaiIcon from "@lobehub/icons-static-svg/icons/openai.svg";
import {
  protocolIcon,
  protocolIconColor,
  protocolLabel,
} from "~/utils/provider/templates";

const props = withDefaults(
  defineProps<{ protocol: string; compact?: boolean }>(),
  { compact: false },
);

// 三种上游协议都是 OpenAI 的接口形态，厂商标记统一用 OpenAI。
const vendorIcons: Record<string, { label: string; icon: string }> = {
  openai: { label: "OpenAI", icon: openaiIcon },
  chat_completions: { label: "OpenAI", icon: openaiIcon },
  responses: { label: "OpenAI", icon: openaiIcon },
  images_generations: { label: "OpenAI", icon: openaiIcon },
};

const vendor = computed(() => vendorIcons[props.protocol] ?? null);
const label = computed(() =>
  vendor.value
    ? `${vendor.value.label} ${protocolLabel(props.protocol)}`
    : protocolLabel(props.protocol),
);
</script>

<template>
  <span
    class="protocol-badge"
    :class="{ 'protocol-badge--compact': compact }"
    :style="{ '--protocol-color': protocolIconColor(protocol) }"
    role="img"
    :aria-label="label"
    :title="label"
  >
    <img
      v-if="vendor"
      :src="vendor.icon"
      :alt="vendor.label"
      class="protocol-badge__vendor"
    />
    <span class="protocol-badge__marker">
      <Icon
        :icon="protocolIcon(protocol)"
        :size="compact ? 8 : 10"
        class="protocol-badge__glyph"
      />
    </span>
  </span>
</template>

<style scoped>
.protocol-badge {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: 0 0 auto;
  width: 28px;
  height: 28px;
  border: 1px solid color-mix(in srgb, var(--st-text-primary) 12%, transparent);
  border-radius: var(--radius-lg);
  background: color-mix(
    in srgb,
    var(--st-text-primary) 7%,
    var(--st-table-row-bg, var(--st-bg-elevated))
  );
}

.protocol-badge__vendor {
  width: 17px;
  height: 17px;
  filter: var(--pr-monochrome-icon-filter);
}

.protocol-badge__marker {
  position: absolute;
  right: -3px;
  bottom: -3px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 14px;
  height: 14px;
  border-radius: 999px;
  background: var(--protocol-color);
  background: color-mix(in srgb, var(--protocol-color) 82%, #000);
  box-shadow: 0 0 0 2px var(--st-table-row-bg, var(--st-bg-elevated));
  color: #fff;
}

.protocol-badge__glyph {
  display: block;
  flex: 0 0 auto;
}

.protocol-badge--compact {
  width: 22px;
  height: 22px;
  border-radius: var(--radius-md);
}

.protocol-badge--compact .protocol-badge__vendor {
  width: 13px;
  height: 13px;
}

.protocol-badge--compact .protocol-badge__marker {
  right: -2px;
  bottom: -2px;
  width: 11px;
  height: 11px;
  box-shadow: 0 0 0 2px var(--st-table-row-bg, var(--st-bg-elevated));
}
</style>
