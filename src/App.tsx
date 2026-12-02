import { useEffect, useMemo, useRef, useState } from "react";
import { backend } from "./backend/client";
import type { CleanupItem, DeleteMode } from "./backend/contracts";
import { ActionBar } from "./components/ActionBar";
import { CategoryPane } from "./components/CategoryPane";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { OverviewPane } from "./components/OverviewPane";
import { ResultToast } from "./components/ResultToast";
import { Sidebar } from "./components/Sidebar";
import { CATEGORY_IDS, CATEGORY_INFO } from "./features/categories";
import { selectedItems } from "./features/selection";
import { isBack, isToggleSidebar } from "./features/shortcuts";
import { useCleanup } from "./features/useCleanup";
import { useHashView, type View } from "./features/useHashView";
import { useSidebarCollapsed } from "./features/useSidebarCollapsed";
import { useSwipeNavigation } from "./features/useSwipeNavigation";

interface PendingClean {
  mode: DeleteMode;
  items: CleanupItem[];
}

const BOTH_WAYS: readonly DeleteMode[] = ["permanent", "trash"];

export default function App() {
  const cleanup = useCleanup();
  const [view, setView, backToOverview] = useHashView();
  const [pending, setPending] = useState<PendingClean | null>(null);
  const [sidebarCollapsed, toggleSidebar] = useSidebarCollapsed();
  const pageArea = useRef<HTMLDivElement>(null);
  const swipe = useSwipeNavigation(pageArea, view, pending === null);
  const home = cleanup.environment?.home ?? "";
  const scanning = CATEGORY_IDS.some((id) => cleanup.categories[id].status === "scanning");

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      // The confirmation dialog keeps the keyboard to itself.
      if (pending) {
        return;
      }
      if (isToggleSidebar(event)) {
        event.preventDefault();
        toggleSidebar();
      } else if (isBack(event) && view !== "overview") {
        event.preventDefault();
        backToOverview();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [pending, view, backToOverview, toggleSidebar]);

  // The action bar acts on what's checked in the category on screen, or everywhere on the overview.
  const chosen = useMemo(
    () =>
      (view === "overview" ? CATEGORY_IDS : [view]).flatMap((id) =>
        selectedItems(cleanup.categories[id].scan?.items ?? [], cleanup.selection[id]),
      ),
    [view, cleanup.categories, cleanup.selection],
  );

  const confirm = (includeRelated: boolean) => {
    if (pending) {
      setPending(null);
      void cleanup.clean(pending.items, pending.mode, includeRelated);
    }
  };

  const reveal = (id: string) => {
    backend.revealItem(id).catch((error: unknown) => console.error("reveal_item failed", error));
  };

  const openSettings = () => {
    backend
      .openFilesAndFoldersSettings()
      .catch((error: unknown) => console.error("open_files_and_folders_settings failed", error));
  };

  const renderPage = (page: View) =>
    page === "overview" ? (
      <OverviewPane
        environment={cleanup.environment}
        categories={cleanup.categories}
        selection={cleanup.selection}
        scanning={scanning}
        onOpen={setView}
      />
    ) : (
      <CategoryPane
        category={page}
        state={cleanup.categories[page]}
        selected={cleanup.selection[page]}
        home={home}
        projectFolders={cleanup.environment?.projectRoots ?? []}
        busy={cleanup.cleaning}
        onToggle={(id) => cleanup.toggle(page, id)}
        onSelect={(ids) => cleanup.select(page, ids)}
        onRescan={() => void cleanup.scanCategory(page)}
        onReveal={reveal}
        onOpenSettings={openSettings}
        onAddProjectFolders={cleanup.addProjectFolders}
        onRemoveProjectFolder={cleanup.removeProjectFolder}
        onBack={backToOverview}
      />
    );

  return (
    <div className="flex h-screen overflow-hidden bg-white text-zinc-900 dark:bg-zinc-900 dark:text-zinc-100">
      <Sidebar
        view={view}
        categories={cleanup.categories}
        environment={cleanup.environment}
        scanning={scanning}
        cleaning={cleanup.cleaning}
        collapsed={sidebarCollapsed}
        onNavigate={setView}
        onRescan={cleanup.scanAll}
        onToggleCollapsed={toggleSidebar}
      />
      <main className="relative flex min-w-0 flex-1 flex-col">
        {/* The part that slides when a page opens or closes, or follows a two-finger swipe
            (see App.css). During a swipe it holds the page it leads to as well. Each page has
            its own background, or the one underneath shows through the one sliding over it. */}
        <div
          ref={pageArea}
          data-swipe={swipe?.direction}
          className="relative min-h-0 flex-1 overflow-hidden [view-transition-name:page]"
        >
          {(swipe ? [view, swipe.target] : [view]).map((page) => (
            <div
              key={page}
              data-layer={page === view ? "current" : "target"}
              inert={page !== view}
              className="absolute inset-0 flex flex-col bg-white dark:bg-zinc-900"
            >
              {renderPage(page)}
            </div>
          ))}
        </div>
        {cleanup.outcome && (
          <ResultToast outcome={cleanup.outcome} onDismiss={cleanup.dismissOutcome} />
        )}
        <ActionBar
          scope={view === "overview" ? "all" : "category"}
          items={chosen}
          busy={cleanup.cleaning || scanning}
          modes={view === "overview" ? BOTH_WAYS : (CATEGORY_INFO[view].modes ?? BOTH_WAYS)}
          onRequest={(mode) =>
            setPending({
              // What a tool removes can't go to the Trash; when that's all there is, the
              // question is about deleting it for good.
              mode: chosen.every((item) => item.command !== null) ? "permanent" : mode,
              items: chosen,
            })
          }
        />
      </main>
      {pending && (
        <ConfirmDialog
          mode={pending.mode}
          items={pending.items}
          home={home}
          onCancel={() => setPending(null)}
          onConfirm={confirm}
        />
      )}
    </div>
  );
}
