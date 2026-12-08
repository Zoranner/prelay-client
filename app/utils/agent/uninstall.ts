import type { AgentItem } from "~/types/relay";

/** 扩展安装的 MCP 只有一条宿主配置，技能包才会连带包内全部 Skill。 */
export function agentUninstallDescription(item: AgentItem): string {
  if (item.kind === "hook") {
    return item.package === null
      ? "卸载会从 Hook 配置中移除这一条，且无法恢复。"
      : `该 Hook 由扩展包“${item.package}”安装，卸载会移除包内全部 Hook，且无法恢复。`;
  }
  if (item.package === null) {
    return "该条目的配置和本地文件将一并删除，且无法恢复。";
  }
  if (item.kind === "plugin") {
    return "卸载插件会移除包内全部 Skill、MCP 和 Hook，且无法恢复。";
  }
  return item.kind === "mcp"
    ? `该 MCP 配置由扩展包“${item.package}”安装，卸载会移除这条配置，且无法恢复。`
    : `该 Skill 属于扩展包“${item.package}”，卸载会移除包内全部 Skill，且无法恢复。`;
}
