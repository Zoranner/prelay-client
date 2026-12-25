import anthropicIcon from "@lobehub/icons-static-svg/icons/anthropic.svg";
import deepseekIcon from "@lobehub/icons-static-svg/icons/deepseek.svg";
import kimiIcon from "@lobehub/icons-static-svg/icons/kimi.svg";
import minimaxIcon from "@lobehub/icons-static-svg/icons/minimax.svg";
import openaiIcon from "@lobehub/icons-static-svg/icons/openai.svg";
import qwenIcon from "@lobehub/icons-static-svg/icons/qwen.svg";
import zhipuIcon from "@lobehub/icons-static-svg/icons/zhipu.svg";

const vendorIcons: Record<string, string> = {
  anthropic: anthropicIcon,
  openai: openaiIcon,
  deepseek: deepseekIcon,
  qwen: qwenIcon,
  kimi: kimiIcon,
  zhipu: zhipuIcon,
  zai: zhipuIcon,
  minimax: minimaxIcon,
};

export function modelBrandIcon(model: {
  vendorId?: string | null;
  id: string;
  displayName: string;
}) {
  const vendorId = model.vendorId?.trim().toLocaleLowerCase();
  if (vendorId) return vendorIcons[vendorId] ?? null;

  const id = model.id.toLocaleLowerCase();
  const name = model.displayName.toLocaleLowerCase();

  if (id.startsWith("gpt") || name.startsWith("gpt")) return openaiIcon;
  if (id.startsWith("deepseek") || name.startsWith("deepseek")) {
    return deepseekIcon;
  }
  if (id.startsWith("qwen") || name.startsWith("qwen")) return qwenIcon;
  if (id.startsWith("kimi") || name.startsWith("kimi") || /^k\d/.test(id)) {
    return kimiIcon;
  }
  if (
    id.startsWith("glm") ||
    name.startsWith("glm") ||
    id.startsWith("zhipu") ||
    id.startsWith("zai")
  ) {
    return zhipuIcon;
  }
  if (id.startsWith("minimax") || name.startsWith("minimax")) {
    return minimaxIcon;
  }
  return null;
}
