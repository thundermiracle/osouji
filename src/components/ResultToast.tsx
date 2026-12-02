import clsx from "clsx";
import { CircleCheck, CircleExclamationPoint, X } from "lucide-react";
import { useEffect } from "react";
import type { FailureReason } from "../backend/contracts";
import { itemTitle } from "../features/categories";
import { baseName, formatBytes, formatCount } from "../features/format";
import type { CleanOutcome } from "../features/useCleanup";

/** How many failures the toast names before summing up the rest. */
const LISTED_FAILURES = 5;

/** A toast with nothing failed goes away by itself; one with failures waits to be closed. */
const SUCCESS_TOAST_MS = 6_000;

const REASONS: Record<FailureReason, string> = {
  notScanned: "スキャン結果にない項目です。再スキャンしてください。",
  refused: "スキャンの後で場所や中身が変わったため、念のため削除しませんでした。",
  missing: "すでにありません。",
  permissionDenied: "macOS に拒否されました。使用中か、権限が足りません。",
  running: "起動中のため削除しませんでした。終了してからもう一度試してください。",
  inUse: "使用中のため削除しませんでした。",
  notRemovable: "Apple のアプリか、別のアカウントのアプリです。Finder から削除してください。",
  cancelled: "管理者のパスワードが入力されなかったため、削除しませんでした。",
  automationDenied:
    "Osouji が Finder を操作することが許可されていません。システム設定の「プライバシーとセキュリティ」→「オートメーション」で、Osouji の「Finder」をオンにしてください。",
  relatedNotRemoved: "アプリはゴミ箱に入れましたが、関連ファイルの一部が残りました。",
  failed: "削除できませんでした。",
};

export function ResultToast({
  outcome,
  onDismiss,
}: {
  outcome: CleanOutcome;
  onDismiss: () => void;
}) {
  const { mode, report, items } = outcome;
  const removedBytes = report.removed.reduce((sum, item) => sum + item.sizeBytes, 0);
  const hasFailures = report.failed.length > 0;
  // What a tool removes is gone for good even when the rest went to the Trash.
  const trashed =
    mode === "trash"
      ? report.removed.filter((removed) => !items.get(removed.id)?.command).length
      : 0;
  const deleted = report.removed.length - trashed;

  useEffect(() => {
    if (hasFailures) {
      return;
    }
    const timer = setTimeout(onDismiss, SUCCESS_TOAST_MS);
    return () => clearTimeout(timer);
  }, [hasFailures, onDismiss]);

  return (
    <div
      role="status"
      className={clsx(
        "absolute right-6 bottom-[4.5rem] z-20 w-[420px] rounded-lg border px-4 py-3 text-[13px] shadow-lg",
        hasFailures
          ? "border-amber-200 bg-amber-50 dark:border-amber-900 dark:bg-amber-950"
          : "border-teal-200 bg-teal-50 dark:border-teal-900 dark:bg-teal-950",
      )}
    >
      <div className="flex items-start gap-2.5">
        {hasFailures ? (
          <CircleExclamationPoint className="mt-0.5 size-4 shrink-0 text-amber-600" aria-hidden />
        ) : (
          <CircleCheck className="mt-0.5 size-4 shrink-0 text-teal-600" aria-hidden />
        )}
        <div className="min-w-0 flex-1 space-y-1">
          {report.removed.length > 0 && (
            <p>
              <b className="font-semibold">
                {formatCount(report.removed.length)} 項目（{formatBytes(removedBytes)}）
              </b>
              を
              {trashed === 0
                ? "完全に削除しました。"
                : deleted === 0
                  ? "ゴミ箱に入れました。"
                  : `削除しました（${formatCount(trashed)} 項目はゴミ箱へ、コマンドで消す ${formatCount(deleted)} 項目は完全に削除）。`}
              {trashed > 0 && (
                <span className="text-zinc-600 dark:text-zinc-400">
                  ゴミ箱を空にするとディスクが空きます。
                </span>
              )}
            </p>
          )}
          {hasFailures && (
            <>
              <p>{formatCount(report.failed.length)} 項目は削除できませんでした。</p>
              <ul className="space-y-0.5 text-[12px] text-zinc-600 dark:text-zinc-400">
                {report.failed.slice(0, LISTED_FAILURES).map((failed) => {
                  const item = items.get(failed.id);
                  return (
                    <li key={failed.id} title={failed.detail ?? undefined}>
                      <span className="font-medium text-zinc-800 dark:text-zinc-200">
                        {item ? itemTitle(item) : baseName(failed.id)}
                      </span>
                      : {REASONS[failed.reason]}
                    </li>
                  );
                })}
                {report.failed.length > LISTED_FAILURES && (
                  <li>ほか {formatCount(report.failed.length - LISTED_FAILURES)} 項目</li>
                )}
              </ul>
            </>
          )}
        </div>
        <button
          type="button"
          onClick={onDismiss}
          aria-label="閉じる"
          className="shrink-0 rounded p-0.5 text-zinc-500 hover:bg-black/5 dark:hover:bg-white/10"
        >
          <X className="size-3.5" aria-hidden />
        </button>
      </div>
    </div>
  );
}
