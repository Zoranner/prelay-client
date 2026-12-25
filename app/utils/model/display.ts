import type { CatalogModelKind } from "~/utils/model/catalog";
import { reasoningEffortLabel } from "~/utils/model/reasoning";

export type ModelColumn = {
  key: string;
  title: string;
  width?: number;
  minWidth?: number;
  ellipsis?: boolean;
  align?: "left" | "center" | "right";
};

export const languageColumns: ModelColumn[] = [
  { key: "model", title: "模型", width: 184 },
  { key: "context", title: "上下文", width: 100, align: "right" },
  { key: "reasoning", title: "推理档位", width: 190, ellipsis: true },
  { key: "input-modalities", title: "输入模态", width: 96 },
  { key: "description", title: "描述", minWidth: 220, ellipsis: true },
];

export const imageColumns: ModelColumn[] = [
  { key: "model", title: "模型", width: 184 },
  { key: "input-modalities", title: "输入模态", width: 96 },
  { key: "output-modalities", title: "输出模态", width: 116, ellipsis: true },
  { key: "description", title: "描述", minWidth: 240, ellipsis: true },
];

export function modelColumns(kind: CatalogModelKind) {
  return kind === "language" ? languageColumns : imageColumns;
}

const modalityLabels: Record<string, string> = {
  text: "文本",
  image: "图像",
  audio: "音频",
  video: "视频",
  file: "文件",
};

const modalityIcons: Record<string, string> = {
  text: "ph:text-aa",
  image: "ph:image",
  audio: "ph:speaker-high",
  video: "ph:video",
  file: "ph:file",
};

export function modalityLabel(value: string) {
  return modalityLabels[value] ?? value;
}

export function modalityIcon(value: string) {
  return modalityIcons[value] ?? "ph:question";
}

export function modalitiesTitle(values: string[]) {
  return values.length ? values.map(modalityLabel).join("、") : undefined;
}

export function modalityText(values: string[]) {
  return values.length ? values.map(modalityLabel).join("、") : "—";
}

export function contextWindowTitle(value: number | null) {
  return value === null ? undefined : `${value.toLocaleString()} tokens`;
}

export function reasoningTags(values: string[]) {
  return values.map(reasoningEffortLabel);
}

export type ModelEmptyState = {
  icon: string;
  title: string;
  description: string;
};

export function modelEmptyState(
  failed: boolean,
  query: string,
): ModelEmptyState {
  if (failed) {
    return {
      icon: "ph:warning-circle",
      title: "无法加载模型目录",
      description: "管理服务没有返回模型目录，请检查连接后重试",
    };
  }
  if (query.trim()) {
    return {
      icon: "ph:magnifying-glass",
      title: "没有匹配的模型",
      description: "换个关键词或模型类型再试",
    };
  }
  return {
    icon: "ph:tray",
    title: "当前分类暂无模型",
    description: "服务端模型目录尚未配置这一类型的模型",
  };
}
