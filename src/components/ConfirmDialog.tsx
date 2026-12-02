import clsx from "clsx";
import { Trash, TriangleExclamationPoint } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import type { CleanupItem, DeleteMode } from "../backend/contracts";
import { itemTitle } from "../features/categories";
import { formatBytes, formatCount, shortenHome } from "../features/format";
import { totalBytes } from "../features/selection";
import { Button } from "./ui/Button";
import { Checkbox } from "./ui/Checkbox";

/** How many items the dialog names before summing up the rest. */
const LISTED_ITEMS = 6;

interface ConfirmDialogProps {
  mode: DeleteMode;
  items: readonly CleanupItem[];
  home: string;
  onCancel: () => void;
  /** `includeRelated`: whether apps take the files they keep in ~/Library with them. */
  onConfirm: (includeRelated: boolean) => void;
}

export function ConfirmDialog({ mode, items, home, onCancel, onConfirm }: ConfirmDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const cancel = useRef<HTMLButtonElement>(null);
  const confirm = useRef<HTMLButtonElement>(null);
  const [includeRelated, setIncludeRelated] = useState(true);
  const relatedCheckboxId = useId();
  const permanent = mode === "permanent";
  const apps = items.filter((item) => item.category === "applications");
  // A tool removes these, so they can't go to the Trash.
  const byCommand = items.filter((item) => item.command !== null);
  // Finder puts these in the Trash, asking for an administrator's password.
  const byFinder = apps.filter((app) => app.hint === "appNeedsAdmin");
  const appsWithLeftovers = apps.filter((app) => app.related.length > 0);
  const relatedBytes = includeRelated
    ? appsWithLeftovers.reduce((sum, app) => sum + app.relatedBytes, 0)
    : 0;

  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    // Deleting for good starts on Cancel, so a stray Return can't do it.
    (permanent ? cancel : confirm).current?.focus();
    return () => element?.close();
  }, [permanent]);

  const listed = items.slice(0, LISTED_ITEMS);

  return (
    <dialog
      ref={dialog}
      aria-labelledby="confirm-title"
      onCancel={(event) => {
        event.preventDefault();
        onCancel();
      }}
      className="m-auto w-full max-w-lg rounded-xl border border-zinc-200 bg-white p-5 text-zinc-900 shadow-2xl backdrop:bg-black/30 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-100"
    >
      <div className="flex gap-3.5">
        <span
          className={clsx(
            "flex size-10 shrink-0 items-center justify-center rounded-full",
            permanent
              ? "bg-red-100 text-red-600 dark:bg-red-950 dark:text-red-400"
              : "bg-teal-100 text-teal-700 dark:bg-teal-950 dark:text-teal-300",
          )}
        >
          {permanent ? (
            <TriangleExclamationPoint className="size-5" aria-hidden />
          ) : (
            <Trash className="size-5" aria-hidden />
          )}
        </span>
        <div className="min-w-0 flex-1">
          <h2 id="confirm-title" className="text-[15px] leading-snug font-semibold">
            {formatCount(items.length)} 項目（{formatBytes(totalBytes(items) + relatedBytes)}）を
            {permanent ? "完全に削除しますか？" : "ゴミ箱に入れますか？"}
          </h2>
          <p className="mt-1.5 text-[12.5px] leading-relaxed text-zinc-600 dark:text-zinc-300">
            {permanent
              ? "完全に削除した項目は元に戻せません。"
              : "ゴミ箱を空にするまでディスクの空きは増えません。Finder の「戻す」は使えないため、戻すときはゴミ箱から元の場所へドラッグしてください。"}
            {permanent &&
              apps.length > 0 &&
              " アプリとその関連ファイルは、完全には削除せずゴミ箱に入れます。"}
            {!permanent &&
              byCommand.length > 0 &&
              ` コマンドで消す ${formatCount(byCommand.length)} 項目はゴミ箱に入れられないため、完全に削除します。`}
            {byFinder.length > 0 &&
              ` 管理者権限が必要なアプリ ${formatCount(byFinder.length)} 個は Finder がゴミ箱に入れるので、管理者のパスワードを求められ、「戻す」も使えます。初めてのときは、Osouji が Finder を操作してよいかも尋ねられます。`}
          </p>
          <ul className="mt-3 max-h-40 space-y-1 overflow-y-auto rounded-lg bg-zinc-50 p-2.5 text-[12px] dark:bg-zinc-900/60">
            {listed.map((item) => (
              <li key={item.id} className="flex gap-2">
                <span className="min-w-0 flex-1 truncate" title={item.command ?? item.path}>
                  {item.command
                    ? `${itemTitle(item)}（${item.command}）`
                    : item.category === "applications"
                      ? `${itemTitle(item)}（${shortenHome(item.path, home)}）`
                      : shortenHome(item.path, home)}
                </span>
                <span className="shrink-0 text-zinc-500 tabular-nums">
                  {formatBytes(item.sizeBytes)}
                </span>
              </li>
            ))}
            {items.length > listed.length && (
              <li className="text-zinc-500">
                ほか {formatCount(items.length - listed.length)} 項目
              </li>
            )}
          </ul>
          {appsWithLeftovers.length > 0 && (
            <div className="mt-3">
              <div className="flex items-start gap-2 text-[12.5px]">
                <Checkbox
                  id={relatedCheckboxId}
                  className="mt-0.5"
                  checked={includeRelated}
                  onChange={() => setIncludeRelated((previous) => !previous)}
                />
                <label htmlFor={relatedCheckboxId}>
                  関連ファイル（設定・データ）も一緒に削除する
                  <span className="block text-[11.5px] text-zinc-500">
                    入れ直したときに設定やデータを引き継ぎたいアプリがあれば、外してください。
                  </span>
                </label>
              </div>
              {includeRelated && (
                <ul className="mt-2 max-h-36 space-y-0.5 overflow-y-auto rounded-lg bg-zinc-50 p-2.5 text-[11.5px] text-zinc-600 dark:bg-zinc-900/60 dark:text-zinc-300">
                  {appsWithLeftovers.flatMap((app) =>
                    app.related.map((path) => (
                      <li key={path} className="truncate" title={path}>
                        {shortenHome(path, home)}
                      </li>
                    )),
                  )}
                </ul>
              )}
            </div>
          )}
        </div>
      </div>
      <div className="mt-5 flex justify-end gap-2">
        <Button ref={cancel} onClick={onCancel}>
          キャンセル
        </Button>
        <Button
          ref={confirm}
          variant={permanent ? "danger" : "primary"}
          onClick={() => onConfirm(includeRelated)}
        >
          {permanent ? "完全に削除" : "ゴミ箱に入れる"}
        </Button>
      </div>
    </dialog>
  );
}
