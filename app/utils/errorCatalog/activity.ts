/**
 * 活动记录的稳定错误码到文案。
 *
 * 活动码是独立码空间，只在活动详情里展示；码表由
 * `prelay-protocol` 的 `ActivityErrorCode` 维护。
 */
export const activityErrorMessages: Record<string, string> = {
  upstream_status: "上游服务返回了错误状态。",
  upstream_connect: "无法连接上游服务。",
  upstream_response_head_timeout: "上游在规定时间内没有返回响应。",
  upstream_invalid_response: "上游返回的内容无法识别。",
  upstream_body: "读取上游响应失败。",
  upstream_error: "上游请求失败。",
  empty_stream: "上游流式响应没有返回内容。",
  stream_error: "流式响应中断。",
  downstream_disconnect: "客户端在响应完成前断开。",
  activity_rollout_incomplete: "活动记录未完整写入。",
  activity_interrupted: "服务重启导致活动记录中断。",
};
