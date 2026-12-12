import { useConfirm, useNotification } from "@stellar/ui";
import type {
  ExtensionCatalogPackage,
  ExtensionInstallResult,
} from "~/types/relay";
import {
  errorText,
  errorTitle,
  toRelayError,
  type RelayError,
} from "~/utils/errors";

type InstallJob = {
  label: string;
  running: boolean;
};

type InstallRequest = {
  package: ExtensionCatalogPackage;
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
          overwrite,
        },
      },
      { notify: false },
    );
  }

  async function confirmOverwrite(
    extension: ExtensionCatalogPackage,
    error: RelayError,
  ) {
    const title = errorTitle(error);
    if (isRuleExtension(extension)) {
      return confirmAction({
        title: title ?? "切换本机全局规则",
        message: errorText(error),
        description: "原规则会备份到 .prelay/backups/rules。",
        confirmText: "切换",
        danger: true,
      });
    }
    return confirmAction({
      title:
        title ?? (isMcpExtension(extension) ? "覆盖 MCP 配置" : "覆盖 Skill"),
      message: errorText(error),
      description: isMcpExtension(extension)
        ? "覆盖会替换该 MCP 服务配置，并更新扩展安装状态。"
        : "覆盖会删除该 Skill 目录中的现有文件，然后写入当前扩展包内容。",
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
        const error = toRelayError(caught);
        if (error.code === "extension_owned_by_other") {
          policyFeedback.reportFailure(
            {
              name: request.package.name,
              code: error.code,
              message: error.message,
              details: error.details,
            },
            { persistent: false },
          );
          await refreshCatalog(request.package);
          return false;
        }
        if (
          error.code !== "extension_target_unmanaged" &&
          error.code !== "extension_target_exists"
        ) {
          throw caught;
        }
        if (!(await confirmOverwrite(request.package, error))) {
          return false;
        }
        result = await run(request, true);
      }
      if (result.warning) {
        notifications.warning(result.warning, {
          title: "Hook 信任配置未生效",
        });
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
