import {
  AppWindow,
  Archive,
  Container,
  Download,
  FolderCode,
  type LucideIcon,
  Package,
  Recycle,
  ScrollText,
} from "lucide-react";
import type {
  CategoryId,
  CleanupItem,
  DeleteMode,
  ItemHint,
  RefusedFolder,
  ScanIssue,
} from "../backend/contracts";
import { baseName, shortenHome } from "./format";
import type { SortOrder } from "./selection";

export interface CategoryInfo {
  title: string;
  description: string;
  icon: LucideIcon;
  /** Tailwind background of the icon tile. */
  tint: string;
  /** Scanned only when asked, because macOS first asks the user to allow access. */
  onDemand?: boolean;
  /** Installed apps aren't junk, so they stay out of the overview's total of files found. */
  notJunk?: boolean;
  /** Where its items can go, when not both ways: apps only to the Trash, Docker's only for good. */
  modes?: readonly DeleteMode[];
}

export const CATEGORY_IDS: readonly CategoryId[] = [
  "applications",
  "appCaches",
  "devCaches",
  "docker",
  "leftovers",
  "logs",
  "projectArtifacts",
  "downloads",
];

export const CATEGORY_INFO: Record<CategoryId, CategoryInfo> = {
  appCaches: {
    title: "アプリのキャッシュ",
    description:
      "アプリが表示や処理を速くするために保存しているデータです。消してもアプリが必要なときに作り直します。Apple のサービスが使うものなど、念のため未選択にしている項目があります。",
    icon: Archive,
    tint: "bg-orange-500",
  },
  devCaches: {
    title: "開発ツールのキャッシュ",
    description:
      "npm・pnpm・Cargo・Homebrew・uv などがダウンロードしたパッケージのキャッシュです。消しても、次に使うときにダウンロードし直されます。どのツールのものか分からないものや、作り直せないものが入りうるものは未選択にしています。",
    icon: Package,
    tint: "bg-emerald-600",
  },
  logs: {
    title: "ログ",
    description:
      "アプリの動作記録やクラッシュレポートです。不具合を調べている途中でなければ消して構いません。",
    icon: ScrollText,
    tint: "bg-slate-500",
  },
  projectArtifacts: {
    title: "開発プロジェクト",
    description:
      "選んだフォルダの中にある、プロジェクトの依存パッケージやビルド結果（node_modules・target・.venv など）です。pnpm install や cargo build でいつでも作り直せますが時間がかかるので、しばらく触っていないプロジェクトから選んでください。",
    icon: FolderCode,
    tint: "bg-indigo-500",
  },
  downloads: {
    title: "ダウンロード",
    description:
      "ダウンロードフォルダの中身です。必要なファイルも混ざっているので、最初は何も選択していません。インストーラ（.dmg・.pkg）や、ずっと前に追加したものから選んでください。",
    icon: Download,
    tint: "bg-blue-500",
    onDemand: true,
  },
  applications: {
    title: "アプリケーション",
    description:
      "使っていないアプリを、設定やキャッシュなど ~/Library に残る関連ファイルと一緒にゴミ箱に入れます。App Store やインストーラで入れたアプリと、この Mac にないアカウントのアプリは Finder がゴミ箱に入れ、そのときに管理者のパスワードを求めます。起動中のアプリ、Apple のアプリ、この Mac の別のアカウントのアプリは選べません。",
    icon: AppWindow,
    tint: "bg-cyan-600",
    notJunk: true,
    modes: ["trash"],
  },
  docker: {
    title: "Docker",
    description:
      "Docker が残しているビルドキャッシュと、どのコンテナも使っていないイメージです。ビルドキャッシュは次のビルドで作り直されます。イメージは docker pull でダウンロードし直せますが、この Mac でビルドしたものは作り直しになるので、最初は選択していません。イメージのサイズにはほかのイメージと共有する部分も含むため、実際に空くのはそれより少ないことがあります。Docker Desktop が起動しているときだけスキャンでき、docker コマンドで完全に削除します（ゴミ箱には入りません）。",
    icon: Container,
    tint: "bg-sky-500",
    modes: ["permanent"],
  },
  leftovers: {
    title: "アプリとツールの残りもの",
    description:
      "アプリやツールが使い終わっても残しているものです。Homebrew の古いバージョン（brew cleanup で消すので、ゴミ箱には入りません）、Kiro CLI の自動更新が一時フォルダに残すディスクイメージとアプリのコピー（マウントされたままのイメージは取り外してから消します）、Chrome の AI 機能のモデル（Chrome を終了しているときだけ消せます。設定で止めないとまたダウンロードされるので、最初は選択していません）を探します。",
    icon: Recycle,
    tint: "bg-rose-500",
  },
};

/** "caution" hints explain why an item starts unchecked; "info" ones just say what it is. */
export type HintTone = "caution" | "info";

export const HINT_INFO: Record<ItemHint, { label: string; explanation: string; tone: HintTone }> = {
  appleService: {
    label: "Apple",
    explanation:
      "macOS や Apple のサービスが使っているキャッシュです。消しても通常は作り直されますが、念のため未選択にしています。",
    tone: "caution",
  },
  keepsState: {
    label: "設定を含む",
    explanation:
      "キャッシュの場所にありますが、ブラウザのプロファイルなど消すと困るデータも入っています。",
    tone: "caution",
  },
  virtualEnv: {
    label: "Python 仮想環境",
    explanation:
      "手で追加したパッケージが入っているかもしれません。pyproject.toml や requirements.txt から作り直せるか確かめてから選んでください。",
    tone: "caution",
  },
  unknownTool: {
    label: "不明なツール",
    explanation:
      "どのツールのものか分からないため未選択にしています。中身を確かめてから選んでください。",
    tone: "caution",
  },
  mayHoldLocalWork: {
    label: "手元の成果物",
    explanation:
      "mvn install した成果物や、pod repo add したリポジトリなど、ダウンロードし直せないものが入っていることがあります。",
    tone: "caution",
  },
  readOnlyFiles: {
    label: "書き込み禁止",
    explanation:
      "中身が書き込み禁止になっていて、ゴミ箱を空にするときに失敗することがあります。Go なら go clean -modcache で消せます。",
    tone: "caution",
  },
  largeDownloads: {
    label: "大きなダウンロード",
    explanation: "AI のモデルなど、ダウンロードし直すと時間がかかるものです。",
    tone: "caution",
  },
  installer: {
    label: "インストーラ",
    explanation: "アプリのインストールが済んでいれば、もう要りません。",
    tone: "info",
  },
  partialDownload: {
    label: "途中のダウンロード",
    explanation: "ダウンロードが途中で止まったファイルです。",
    tone: "info",
  },
  appleApp: {
    label: "Apple",
    explanation: "Apple のアプリです。ここからは削除しません。",
    tone: "caution",
  },
  appRunning: {
    label: "起動中",
    explanation: "起動中のアプリは削除できません。終了してから再スキャンしてください。",
    tone: "caution",
  },
  appNeedsAdmin: {
    label: "管理者権限が必要",
    explanation:
      "App Store やインストーラで入れたアプリか、この Mac にないアカウント（前の Mac から移したときの名残など）のアプリです。ゴミ箱に入れるときに Finder が管理者のパスワードを求めます。",
    tone: "caution",
  },
  appOtherAccount: {
    label: "別のアカウント",
    explanation:
      "この Mac の別のアカウントが入れたアプリです。そのアカウントの人が使っているかもしれないので、ここからは削除しません。",
    tone: "caution",
  },
  dockerImage: {
    label: "イメージ",
    explanation:
      "どのコンテナも使っていないイメージです。docker pull でダウンロードし直せますが、この Mac でビルドしたものは作り直しになります。サイズにはほかのイメージと共有する部分も含みます。",
    tone: "caution",
  },
  dockerUsageUnknown: {
    label: "使用中か不明",
    explanation:
      "コンテナの一覧を読めなかったため、使われているか確かめられません。Docker Desktop を再起動してから再スキャンしてください。",
    tone: "caution",
  },
  redownloads: {
    label: "再ダウンロードされる",
    explanation:
      "Chrome の AI 機能のためのモデルです。chrome://flags の「Optimization Guide On Device Model」を Disabled にしないと、Chrome がまたダウンロードします。",
    tone: "caution",
  },
  ownerRunning: {
    label: "起動中",
    explanation: "これを使うアプリが起動中のため消せません。終了してから再スキャンしてください。",
    tone: "caution",
  },
};

export interface DateColumn {
  label: string;
  of: (item: CleanupItem) => number | null;
}

const DATE_ADDED: DateColumn = { label: "追加日", of: (item) => item.addedMs };
const LAST_USED: DateColumn = { label: "最終使用", of: (item) => item.lastUsedMs };
const LAST_MODIFIED: DateColumn = { label: "最終更新", of: (item) => item.lastModifiedMs };
// Docker's items keep when the image was made where files keep when they last changed.
const CREATED: DateColumn = { label: "作成日", of: (item) => item.lastModifiedMs };

/**
 * The date a category's list shows. Downloads use the date added: a folder unzipped yesterday
 * can hold files last modified years ago. Apps use when they were last opened, Docker's images
 * when they were made.
 */
export function dateColumn(category: CategoryId): DateColumn {
  switch (category) {
    case "downloads":
      return DATE_ADDED;
    case "applications":
      return LAST_USED;
    case "docker":
      return CREATED;
    default:
      return LAST_MODIFIED;
  }
}

/**
 * How a category's list starts out sorted: apps by when they were last opened, the longest
 * unused first, since those are the ones to uninstall; everything else largest first.
 */
export function defaultSort(category: CategoryId): SortOrder {
  return category === "applications"
    ? { key: "date", descending: false }
    : { key: "size", descending: true };
}

export function issueMessage(category: CategoryId, issue: ScanIssue): string {
  if (issue === "toolMissing") {
    return category === "docker"
      ? "Docker が見つかりませんでした。Docker Desktop が入っていればスキャンできます。"
      : "必要なツールが見つかりませんでした。";
  }
  if (issue === "notRunning") {
    return category === "docker"
      ? "Docker が起動していません。Docker Desktop を起動してから再スキャンしてください。"
      : "ツールが応答しませんでした。";
  }
  if (issue === "toolFailed") {
    return category === "docker"
      ? "Docker からイメージの一覧を読めませんでした。Docker Desktop を再起動してから再スキャンしてください。"
      : "ツールから一覧を読めませんでした。";
  }
  if (issue === "permissionDenied") {
    return category === "downloads"
      ? "ダウンロードフォルダへのアクセスが許可されていません。システム設定の「プライバシーとセキュリティ」→「ファイルとフォルダ」で、Osouji の「ダウンロードフォルダ」をオンにしてください。"
      : "macOS にアクセスを拒否されました。システム設定の「プライバシーとセキュリティ」→「フルディスクアクセス」で Osouji を許可すると読めるようになります。";
  }
  if (issue === "notConfigured") {
    return category === "projectArtifacts"
      ? "プロジェクトを置いているフォルダをまだ選んでいません。開くと選べます"
      : "探す場所をまだ選んでいません。";
  }
  return category === "projectArtifacts"
    ? "選んだフォルダが見つかりませんでした。移動したり名前を変えたりしたときは、選び直してください。"
    : "フォルダが見つかりませんでした。";
}

/** Why a picked folder wasn't added to the project folders. */
export function refusalMessage(refused: RefusedFolder, home: string): string {
  const folder = shortenHome(refused.path, home);
  switch (refused.reason) {
    case "home":
      return `${folder} はホームフォルダ全体（またはその上）なので選べません。プロジェクトを置いているフォルダを選んでください。`;
    case "library":
      return `${folder} は ~/Library の中で、アプリが自分のファイルを置く場所なので選べません。`;
    case "applications":
      return `${folder} はアプリケーションのフォルダなので選べません。`;
    case "notAFolder":
      return `${folder} はフォルダとして読めなかったので、追加しませんでした。`;
  }
}

/**
 * The name shown for an item: its project's folder for project artifacts, the tool for dev
 * caches, the app's name without ".app" for apps, else its own name.
 */
export function itemTitle(item: CleanupItem): string {
  if (item.category === "projectArtifacts" && item.project) {
    return baseName(item.project);
  }
  if (item.category === "applications") {
    return item.name.replace(/\.app$/, "");
  }
  return item.tool ?? item.name;
}
