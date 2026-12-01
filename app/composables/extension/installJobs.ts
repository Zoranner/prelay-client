import { useConfirm, useNotification } from "@stellar/ui";
import type {
  AgentClient,
  ExtensionCatalogPackage,
  ExtensionInstallResult,
} from "~/types/relay";
import { errorText, toRelayError } from "~/utils/errors";

type InstallJob = {
  label: string;
  running: boolean;
};

type InstallRequest = {
  package: ExtensionCatalogPackage;
  clients: AgentClient[];
};

function busyLabel(extension: ExtensionCatalogPackage) {
  if (extension.installAction === "update") return "更新中";
  if (extension.installAction === "partial") return "补装中";
  if (extension.installAction === "switch") return "切换中";
  return "安装中";
}

function isMcpExtension(extension: ExtensionCatalogPackage) {
  return extension.artifacts.some((artifact) => artifact.kind === "mcp");
}

function isRuleExtension(extension: ExtensionCatalogPackage) {
  return extension.catalogKind === "rule";
}

export function useExtensionInstallJobs() {
  const jobs = useState<Record<string, InstallJob>>(
    "extension-install-jobs",
    () => ({}),
  );
  const { invokeLocalCommand } = useLocalCommand();
  const extensionCatalog = useExtensionCatalog();
  const notifications = useNotification();
  const policyFeedback = useExtensionPolicyFeedback();
  const { confirm: confirmAction } = useConfirm();
  const activeJobs = computed<Record<string, InstallJob>>(() =>
    Object.fromEntries(
      Object.entries(jobs.value).map(([name, job]) => [
        name,
        { label: job.label, running: job.running },
      ]),
    ),
  );

  async function run(request: InstallRequest, overwrite: boolean) {
    return invokeLocalCommand<ExtensionInstallResult>(
      "extensions_install",
      {
        request: {
          package: request.package,
          clients: request.clients,
          overwrite,
        },
      },
      { notify: false },
    );
  }

  async function confirmOverwrite(
    extension: ExtensionCatalogPackage,
    detail?: string,
  ) {
    if (isRuleExtension(extension)) {
      return confirmAction({
        title: "切换本机全局规则",
        message: "本机全局规则将被替换，是否继续？",
        description: `${detail ?? "切换会用当前规则包内容替换本机全局规则文档。"} 旧规则内容会备份到 .prelay/backups/rules。`,
        confirmText: "切换",
        danger: true,
      });
    }
    return confirmAction({
      title: isMcpExtension(extension) ? "覆盖已有 MCP 配置" : "覆盖已有技能",
      message: isMcpExtension(extension)
        ? "目标 MCP 服务名已存在，是否覆盖安装？"
        : "目标技能目录已存在，是否覆盖安装？",
      description: isMcpExtension(extension)
        ? "覆盖会替换目标 MCP 服务配置，并更新当前扩展包的版本记录。"
        : "覆盖会删除该技能目录中的现有文件，然后写入当前扩展包内容。",
      confirmText: "覆盖",
      danger: true,
    });
  }

  async function refreshCatalogKind(
    kind: ExtensionCatalogPackage["catalogKind"],
  ) {
    try {
      await extensionCatalog.load(kind, true);
    } catch {
      // 目录刷新失败由列表空态和管理接口状态呈现。
    }
  }

  async function refreshCatalog(extension: ExtensionCatalogPackage) {
    await refreshCatalogKind(extension.catalogKind);
  }

  function setJob(
    extension: ExtensionCatalogPackage,
    label: string,
    running: boolean,
  ) {
    jobs.value = {
      ...jobs.value,
      [extension.name]: { label, running },
    };
  }

  function removeJob(name: string) {
    if (!jobs.value[name]) return;
    const next = { ...jobs.value };
    delete next[name];
    jobs.value = next;
  }

  async function install(request: InstallRequest) {
    const name = request.package.name;
    if (jobs.value[name]) return false;
    setJob(request.package, busyLabel(request.package), true);
    try {
      let result: ExtensionInstallResult;
      try {
        result = await run(request, false);
      } catch (caught) {
        const error = caught as { code?: string; message?: string };
        if (error.code === "extension_owned_by_other") {
          policyFeedback.reportFailure({
            name: request.package.name,
            code: error.code,
            message: error.message ?? errorText(toRelayError(caught)),
          });
          await refreshCatalog(request.package);
          return false;
        }
        if (error.code !== "extension_target_exists") throw caught;
        if (!(await confirmOverwrite(request.package, error.message)))
          return false;
        result = await run(request, true);
      }
      if (result.warning) {
        notifications.warning(result.warning, { title: "Hook 信任未写入" });
      }
      notifications.success(result.message || "扩展已安装");
      await refreshCatalog(request.package);
      return true;
    } catch (caught) {
      notifications.error(errorText(toRelayError(caught)), {
        title: "扩展安装失败",
      });
      await refreshCatalog(request.package);
      return false;
    } finally {
      removeJob(name);
    }
  }

  return { activeJobs, install };
}
