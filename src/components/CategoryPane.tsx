import {
  ChevronLeft,
  FolderPlus,
  RefreshCw,
  Settings,
  Sparkles,
  TriangleExclamationPoint,
} from "lucide-react";
import type { ReactNode } from "react";
import type { CategoryId, CleanupItem, RefusedFolder } from "../backend/contracts";
import { CATEGORY_INFO, dateColumn, defaultSort, issueMessage } from "../features/categories";
import { formatCount, shortenHome } from "../features/format";
import {
  defaultIds,
  foundSize,
  idsOlderThan,
  idsWithHint,
  removableItems,
} from "../features/selection";
import type { CategoryState } from "../features/useCleanup";
import { ItemTable } from "./ItemTable";
import { FolderNotes, ProjectFolderList, useProjectFolderChanges } from "./ProjectFolders";
import { Button } from "./ui/Button";
import { IconTile } from "./ui/IconTile";
import { Spinner } from "./ui/Spinner";

/** Project folders untouched this long are what the quick-select button picks. */
const STALE_PROJECT_DAYS = 30;
/** Downloads added this long ago are what the quick-select button picks. */
const OLD_DOWNLOAD_DAYS = 90;
/** Apps not opened this long are what the quick-select button picks. */
const UNUSED_APP_DAYS = 90;

interface QuickSelect {
  label: string;
  /** Picks from the items that can be checked at all. */
  ids: (items: readonly CleanupItem[], now: number) => Iterable<string>;
}

/** Buttons that check a sensible part of a category, besides all and none. */
function quickSelects(category: CategoryId): QuickSelect[] {
  const dateOf = dateColumn(category).of;
  switch (category) {
    case "projectArtifacts":
      return [
        {
          label: `${STALE_PROJECT_DAYS}日以上触っていないものを選択`,
          ids: (items, now) => idsOlderThan(items, STALE_PROJECT_DAYS, now, dateOf),
        },
      ];
    case "downloads":
      return [
        {
          label: "インストーラなどを選択",
          ids: (items) => idsWithHint(items, ["installer", "partialDownload"]),
        },
        {
          label: `${OLD_DOWNLOAD_DAYS}日以上前に追加したものを選択`,
          ids: (items, now) => idsOlderThan(items, OLD_DOWNLOAD_DAYS, now, dateOf),
        },
      ];
    case "applications":
      return [
        {
          label: `${UNUSED_APP_DAYS}日以上使っていないものを選択`,
          ids: (items, now) => idsOlderThan(items, UNUSED_APP_DAYS, now, dateOf),
        },
      ];
    default:
      return [{ label: "おすすめに戻す", ids: (items) => defaultIds(items) }];
  }
}

interface CategoryPaneProps {
  category: CategoryId;
  state: CategoryState;
  selected: ReadonlySet<string>;
  home: string;
  /** The folders the user chose to look for projects in. */
  projectFolders: readonly string[];
  busy: boolean;
  onToggle: (id: string) => void;
  onSelect: (ids: Iterable<string>) => void;
  onRescan: () => void;
  onReveal: (id: string) => void;
  onOpenSettings: () => void;
  onAddProjectFolders: () => Promise<RefusedFolder[]>;
  onRemoveProjectFolder: (folder: string) => Promise<RefusedFolder[]>;
  onBack: () => void;
}

export function CategoryPane({
  category,
  state,
  selected,
  home,
  projectFolders,
  busy,
  onToggle,
  onSelect,
  onRescan,
  onReveal,
  onOpenSettings,
  onAddProjectFolders,
  onRemoveProjectFolder,
  onBack,
}: CategoryPaneProps) {
  const info = CATEGORY_INFO[category];
  const date = dateColumn(category);
  const items = state.scan?.items ?? [];
  // The select buttons only ever pick what can be checked: a running app, say, can't.
  const checkable = removableItems(items);
  const scanning = state.status === "scanning";
  const now = Date.now();
  const folderChanges = useProjectFolderChanges(onAddProjectFolders, onRemoveProjectFolder);
  const choosesFolders = category === "projectArtifacts";
  // The project folders are listed below, where they can be changed.
  const roots = choosesFolders
    ? ""
    : (state.scan?.roots ?? []).map((root) => shortenHome(root, home)).join("、");

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <header
        data-tauri-drag-region
        className="shrink-0 border-b border-zinc-200 px-8 pt-3 pb-4 dark:border-zinc-800"
      >
        {/* The title bar's strip: dragging moves the window, the button goes back. */}
        <div data-tauri-drag-region className="flex h-9 items-center">
          <Button
            size="sm"
            variant="ghost"
            onClick={onBack}
            title="概要に戻る（⌘[）"
            aria-label="概要に戻る"
            className="-ml-2.5"
          >
            <ChevronLeft className="size-4" aria-hidden />
            概要
          </Button>
        </div>
        <div className="mt-1 flex items-center gap-3">
          <IconTile icon={info.icon} tint={info.tint} size="lg" />
          <div className="min-w-0 flex-1">
            <h1 className="text-[20px] leading-tight font-semibold">{info.title}</h1>
            <p className="truncate text-[12px] text-zinc-500" title={roots}>
              {roots ? `${roots} を検索` : " "}
            </p>
          </div>
          <div className="shrink-0 text-right">
            <div className="text-[22px] leading-tight font-semibold tabular-nums">
              {foundSize(state.scan)}
            </div>
            <div className="text-[11px] text-zinc-500 tabular-nums">
              {formatCount(items.length)} 項目
            </div>
          </div>
        </div>
        <p className="mt-3 max-w-3xl text-[12.5px] leading-relaxed text-zinc-600 dark:text-zinc-400">
          {info.description}
        </p>
        {choosesFolders && projectFolders.length > 0 && (
          <>
            <ProjectFolderList
              folders={projectFolders}
              home={home}
              changes={folderChanges}
              busy={busy}
            />
            <FolderNotes changes={folderChanges} home={home} />
          </>
        )}
        <div className="mt-3.5 flex flex-wrap items-center gap-2">
          <Button
            size="sm"
            onClick={() => onSelect(checkable.map((item) => item.id))}
            disabled={busy || checkable.length === 0}
          >
            すべて選択
          </Button>
          <Button size="sm" onClick={() => onSelect([])} disabled={busy || selected.size === 0}>
            選択解除
          </Button>
          {quickSelects(category).map((quick) => (
            <Button
              key={quick.label}
              size="sm"
              onClick={() => onSelect(quick.ids(checkable, now))}
              disabled={busy || checkable.length === 0}
            >
              {quick.label}
            </Button>
          ))}
          <Button
            size="sm"
            variant="ghost"
            onClick={onRescan}
            disabled={busy || scanning}
            className="ml-auto"
          >
            <RefreshCw className="size-3.5" aria-hidden />
            {state.status === "idle" ? "スキャン" : "再スキャン"}
          </Button>
        </div>
      </header>
      {state.status === "idle" ? (
        <EmptyState
          icon={<info.icon className="size-6 text-zinc-400" aria-hidden />}
          title="まだスキャンしていません"
          detail="スキャンすると、macOS がこのフォルダへのアクセスを許可するか尋ねます。許可すると、次からは起動したときにスキャンします。"
          action={
            <Button variant="primary" onClick={onRescan} disabled={busy}>
              スキャンする
            </Button>
          }
        />
      ) : state.status === "failed" ? (
        <EmptyState
          icon={<TriangleExclamationPoint className="size-6 text-amber-500" aria-hidden />}
          title="スキャンに失敗しました"
          detail={state.error ?? ""}
        />
      ) : scanning && !state.scan ? (
        <EmptyState icon={<Spinner className="size-6" />} title="スキャン中…" />
      ) : choosesFolders && state.scan?.issue === "notConfigured" ? (
        <EmptyState
          icon={<FolderPlus className="size-6 text-zinc-400" aria-hidden />}
          title="プロジェクトを置いているフォルダを選んでください"
          detail="選んだフォルダの中から node_modules・target・.venv などを探します。いくつでも選べ、あとから追加や削除もできます。ホームフォルダ全体や ~/Library の中は選べません。"
          action={
            <div className="flex flex-col items-center">
              <Button
                variant="primary"
                onClick={() => void folderChanges.add()}
                disabled={busy || folderChanges.changing}
              >
                フォルダを選ぶ…
              </Button>
              <FolderNotes changes={folderChanges} home={home} />
            </div>
          }
        />
      ) : items.length === 0 ? (
        <EmptyState
          icon={<Sparkles className="size-6 text-teal-500" aria-hidden />}
          title={
            state.scan?.issue ? "スキャンできませんでした" : "消せるものは見つかりませんでした"
          }
          detail={state.scan?.issue ? issueMessage(category, state.scan.issue) : undefined}
          action={
            state.scan?.issue === "permissionDenied" && category === "downloads" ? (
              <Button onClick={onOpenSettings}>
                <Settings className="size-4" aria-hidden />
                システム設定を開く
              </Button>
            ) : undefined
          }
        />
      ) : (
        <ItemTable
          items={items}
          selected={selected}
          home={home}
          now={now}
          dateLabel={date.label}
          dateOf={date.of}
          initialSort={defaultSort(category)}
          busy={busy}
          onToggle={onToggle}
          onSelect={onSelect}
          onReveal={onReveal}
        />
      )}
    </div>
  );
}

function EmptyState({
  icon,
  title,
  detail,
  action,
}: {
  icon: ReactNode;
  title: string;
  detail?: string;
  action?: ReactNode;
}) {
  return (
    <div className="flex flex-1 flex-col items-center justify-center gap-2 px-8 pb-10 text-center text-zinc-500">
      {icon}
      <p className="text-[14px] font-medium text-zinc-700 dark:text-zinc-300">{title}</p>
      {detail && <p className="max-w-md text-[12px] leading-relaxed">{detail}</p>}
      {action && <div className="mt-2">{action}</div>}
    </div>
  );
}
