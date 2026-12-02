import { ChevronRight } from "lucide-react";
import type { CategoryId, DiskSpace, EnvironmentInfo } from "../backend/contracts";
import { CATEGORY_IDS, CATEGORY_INFO, issueMessage } from "../features/categories";
import { formatBytes, formatCount, shortenHome } from "../features/format";
import { foundSize, type Selection, selectedItems, totalBytes } from "../features/selection";
import type { CategoryState, CategoryStates } from "../features/useCleanup";
import { IconTile } from "./ui/IconTile";
import { Spinner } from "./ui/Spinner";

interface OverviewPaneProps {
  environment: EnvironmentInfo | null;
  categories: CategoryStates;
  selection: Selection;
  scanning: boolean;
  onOpen: (category: CategoryId) => void;
}

export function OverviewPane({
  environment,
  categories,
  selection,
  scanning,
  onOpen,
}: OverviewPaneProps) {
  // Installed apps aren't junk, so they don't count toward what was found, nor toward the part
  // of it that's checked; checked apps are mentioned on their own.
  const excluded = CATEGORY_IDS.filter((id) => CATEGORY_INFO[id].notJunk);
  const junk = CATEGORY_IDS.filter((id) => !CATEGORY_INFO[id].notJunk);
  const excludedTitles = excluded.map((id) => CATEGORY_INFO[id].title).join("・");
  const checked = (id: CategoryId) =>
    selectedItems(categories[id].scan?.items ?? [], selection[id]);
  const all = junk.flatMap((id) => categories[id].scan?.items ?? []);
  const chosen = junk.flatMap(checked);
  const chosenExcluded = excluded.flatMap(checked);
  const chosenBytes = totalBytes(chosen);

  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <header data-tauri-drag-region className="px-8 pt-12 pb-7">
        <p className="text-[13px] font-medium text-zinc-500">
          見つかった不要ファイル（{excludedTitles}を除く）
        </p>
        <div className="mt-1 flex items-baseline gap-3">
          <span className="text-[40px] leading-none font-semibold tracking-tight tabular-nums">
            {formatBytes(totalBytes(all))}
          </span>
          {scanning && (
            <span className="flex items-center gap-1.5 text-[12px] text-zinc-500">
              <Spinner />
              スキャン中…
            </span>
          )}
        </div>
        <p className="mt-2.5 text-[13px] text-zinc-500">
          そのうち
          <b className="font-semibold text-zinc-800 dark:text-zinc-100">
            {formatBytes(chosenBytes)}（{formatCount(chosen.length)} 項目）
          </b>
          をおすすめとして選択しています。
          {chosenExcluded.length > 0 && (
            <>
              ほかに{excludedTitles}で
              <b className="font-semibold text-zinc-800 dark:text-zinc-100">
                {formatBytes(totalBytes(chosenExcluded))}（{formatCount(chosenExcluded.length)}{" "}
                項目）
              </b>
              を選択しています。
            </>
          )}
          中身を確かめるときはカテゴリを開いてください。
        </p>
        {environment?.disk && (
          <DiskBar
            disk={environment.disk}
            selectedBytes={chosenBytes + totalBytes(chosenExcluded)}
          />
        )}
      </header>
      <section className="space-y-2 px-8 pb-8">
        {CATEGORY_IDS.map((id) => (
          <CategoryCard
            key={id}
            id={id}
            state={categories[id]}
            selected={selection[id]}
            home={environment?.home ?? ""}
            onOpen={onOpen}
          />
        ))}
      </section>
    </div>
  );
}

function DiskBar({ disk, selectedBytes }: { disk: DiskSpace; selectedBytes: number }) {
  const used = disk.totalBytes - disk.availableBytes;
  const reclaimable = Math.min(selectedBytes, used);
  const width = (bytes: number) => `${(bytes / disk.totalBytes) * 100}%`;

  return (
    <div className="mt-6 max-w-2xl">
      <div className="flex h-2.5 overflow-hidden rounded-full bg-zinc-200 dark:bg-zinc-800">
        <div
          className="bg-zinc-400 dark:bg-zinc-500"
          style={{ width: width(used - reclaimable) }}
        />
        <div className="bg-teal-500" style={{ width: width(reclaimable) }} />
      </div>
      <div className="mt-2 flex flex-wrap gap-x-5 gap-y-1 text-[12px] text-zinc-500">
        <Legend swatch="bg-zinc-400 dark:bg-zinc-500" label="使用済み" value={formatBytes(used)} />
        <Legend swatch="bg-teal-500" label="選択中" value={formatBytes(reclaimable)} />
        <Legend
          swatch="bg-zinc-200 dark:bg-zinc-700"
          label="空き"
          value={`${formatBytes(disk.availableBytes)} / ${formatBytes(disk.totalBytes)}`}
        />
      </div>
    </div>
  );
}

function Legend({ swatch, label, value }: { swatch: string; label: string; value: string }) {
  return (
    <span className="flex items-center gap-1.5">
      <span className={`size-2 rounded-full ${swatch}`} />
      {label}
      <span className="text-zinc-700 tabular-nums dark:text-zinc-300">{value}</span>
    </span>
  );
}

function CategoryCard({
  id,
  state,
  selected,
  home,
  onOpen,
}: {
  id: CategoryId;
  state: CategoryState;
  selected: ReadonlySet<string>;
  home: string;
  onOpen: (category: CategoryId) => void;
}) {
  const info = CATEGORY_INFO[id];
  const items = state.scan?.items ?? [];
  const chosen = selectedItems(items, selected);

  let detail: string;
  if (state.status === "idle") {
    detail = "まだスキャンしていません。開くとスキャンできます";
  } else if (state.status === "scanning" && !state.scan) {
    detail = "スキャン中…";
  } else if (state.status === "failed") {
    detail = `スキャンに失敗しました: ${state.error ?? ""}`;
  } else if (state.scan?.issue && items.length === 0) {
    detail = issueMessage(id, state.scan.issue);
  } else {
    const roots = (state.scan?.roots ?? []).map((root) => shortenHome(root, home)).join("、");
    const count = `${formatCount(items.length)} 項目`;
    // Docker has no folders to name.
    detail = roots ? `${roots} · ${count}` : count;
  }

  return (
    <button
      type="button"
      onClick={() => onOpen(id)}
      className="flex w-full items-center gap-4 rounded-xl border border-zinc-200 bg-white px-4 py-3.5 text-left shadow-xs transition-colors hover:border-zinc-300 hover:bg-zinc-50 dark:border-zinc-800 dark:bg-zinc-900 dark:hover:border-zinc-700 dark:hover:bg-zinc-800/60"
    >
      <IconTile icon={info.icon} tint={info.tint} size="lg" />
      <span className="min-w-0 flex-1">
        <span className="block text-[14px] font-medium">{info.title}</span>
        <span className="block truncate text-[12px] text-zinc-500">{detail}</span>
      </span>
      <span className="shrink-0 text-right">
        <span className="block text-[15px] font-semibold tabular-nums">
          {foundSize(state.scan)}
        </span>
        <span className="block text-[11px] text-zinc-500 tabular-nums">
          {chosen.length > 0 ? `${formatBytes(totalBytes(chosen))} を選択` : "未選択"}
        </span>
      </span>
      <ChevronRight className="size-4 shrink-0 text-zinc-400" aria-hidden />
    </button>
  );
}
