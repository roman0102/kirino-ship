import type { Locale } from "./types";

export interface Dict {
  appName: string;
  appTag: string;
  openConfig: string;
  saveConfig: string;
  loadDemo: string;
  step1Title: string;
  step1Sub: string;
  step2Title: string;
  step2Sub: string;
  step3Title: string;
  step3Sub: string;
  step4Title: string;
  step4Sub: string;
  freeBadge: string;
  localBadge: string;
  itchUser: string;
  itchProject: string;
  version: string;
  gameTitle: string;
  classification: string;
  tagline: string;
  taglineHintOk: string;
  taglineHintOver: string;
  descriptionHtml: string;
  editMode: string;
  previewMode: string;
  devlogSection: string;
  devlogTitle: string;
  devlogKind: string;
  devlogBody: string;
  assetsSection: string;
  coverLabel: string;
  bannerLabel: string;
  screenshotsLabel: string;
  addChannel: string;
  autoPackAll: string;
  channelName: string;
  channelPlatform: string;
  channelSource: string;
  channelDisplay: string;
  channelWrap: string;
  wrapNone: string;
  wrapAppimage: string;
  wrapWebgl: string;
  manualWebOnly: string;
  versionlessTip: string;
  runPreflight: string;
  shippableReady: string;
  shippableBlocked: string;
  filterAll: string;
  filterIssues: string;
  butlerCardTitle: string;
  butlerDetected: string;
  butlerMissing: string;
  directPushMode: string;
  copyCmdMode: string;
  dryRunLabel: string;
  pushAllNow: string;
  copyAllCmds: string;
  ciGenBtn: string;
  ciModalTitle: string;
  ciModalDesc: string;
  copyYaml: string;
  bridgeCardTitle: string;
  bridgeDesc: string;
  bridgeOn: string;
  bridgeOff: string;
  exportPayloadBtn: string;
  bridgeStepsTitle: string;
  bridgeStep1: string;
  bridgeStep2: string;
  bridgeStep3: string;
  copiedToast: string;
  savedToast: string;
  packedToast: string;
  remove: string;
}

export const I18N: Record<Locale, Dict> = {
  zh: {
    appName: "Kirino Ship",
    appTag: "itch.io 一键体检 · 打包 · 上架神器",
    openConfig: "打开 ship.toml",
    saveConfig: "保存配置",
    loadDemo: "载入 Kirino Go 样例",
    step1Title: "1. 商店主页与更新日志",
    step1Sub: "字数实时防超限 · 预览 HTML",
    step2Title: "2. 安装包与发布渠道",
    step2Sub: "Linux AppImage / WebGL 自动封装",
    step3Title: "3. 上架前自动体检",
    step3Sub: "S01–S14 零坑拦截",
    step4Title: "4. 一键推包与网页回填",
    step4Sub: "butler 自动推送 + Chrome 助手",
    freeBadge: "100% 免费开源",
    localBadge: "零密码 · 纯本地",
    itchUser: "itch.io 用户名",
    itchProject: "项目网址短名 (slug)",
    version: "当前版本号",
    gameTitle: "游戏 / 工具名称",
    classification: "作品分类",
    tagline: "一句话简介 (Tagline)",
    taglineHintOk: "长度完美，itch.io 商店卡片完整显示不截断",
    taglineHintOver: "已超出 itch.io 100 字符限制！请精简后再填表",
    descriptionHtml: "商店主页详细说明 (HTML)",
    editMode: "编辑 HTML",
    previewMode: "实时效果预览",
    devlogSection: "版本更新日志 (Devlog)",
    devlogTitle: "Devlog 标题",
    devlogKind: "日志分类",
    devlogBody: "更新内容 (Markdown)",
    assetsSection: "封面、横幅与截图路径",
    coverLabel: "封面图（推荐 630×500）",
    bannerLabel: "页面横幅（推荐 960×280）",
    screenshotsLabel: "截图清单（每行一个路径，建议 3–6 张）",
    addChannel: "新增平台渠道",
    autoPackAll: "一键自动打包封装",
    channelName: "渠道固定名（勿带版本号）",
    channelPlatform: "目标平台",
    channelSource: "本地构建文件或文件夹路径",
    channelDisplay: "itch.io 显示名称 (Display Name)",
    channelWrap: "自动封装修复",
    wrapNone: "原样直接推送",
    wrapAppimage: "自动封为 Linux itch-ready ZIP（.itch.toml + 防 FUSE 崩溃脚本）",
    wrapWebgl: "自动修复 WebGL ZIP（提取根 index.html + 清除 .DS_Store）",
    manualWebOnly: "标记为网页手动安装（适用于 .deb/.rpm）",
    versionlessTip: "小技巧：渠道名不要带版本号（例如用 windows-desktop 而不是 win-v0.8），这样以后每次更新 itch.io 都会自动保留你的 Display Name 和平台勾选，再也不用反复改名！",
    runPreflight: "重新体检",
    shippableReady: "全部核心体检通过 · 可以放心上架",
    shippableBlocked: "发现阻塞项 · 建议先修复再推送",
    filterAll: "全部项目",
    filterIssues: "仅看警告与错误",
    butlerCardTitle: "安装包差分自动推送（官方 butler CLI）",
    butlerDetected: "已检测到本机 butler",
    butlerMissing: "本机未安装 butler（仍可一键复制命令或生成 GitHub Actions 自动推送）",
    directPushMode: "本机直接推送",
    copyCmdMode: "只复制命令",
    dryRunLabel: "先演练检查（不实际上传）",
    pushAllNow: "一键推送全部渠道到 itch.io",
    copyAllCmds: "复制全部 butler 推送命令",
    ciGenBtn: "生成 GitHub Actions 全自动发版脚本",
    ciModalTitle: "GitHub Actions 零手动发版工作流 (.github/workflows/ship-itch.yml)",
    ciModalDesc: "在 GitHub 仓库 Secrets 里填一次 BUTLER_API_KEY，以后每次发布新版本全平台安装包自动差分推送到 itch.io！",
    copyYaml: "复制 YAML",
    bridgeCardTitle: "商店文案 1 秒回填（Chrome / Edge 扩展联动）",
    bridgeDesc: "不碰密码、不绕验证码：开启本地直连桥后，在你已登录的 itch.io 编辑页点一下浏览器扩展图标，自动填入标题、简介、HTML 描述与 Devlog！",
    bridgeOn: "本地直连桥已开启 (127.0.0.1:47891)",
    bridgeOff: "开启本地直连桥",
    exportPayloadBtn: "导出 kirino-ship-payload.json",
    bridgeStepsTitle: "30 秒完成网页端更新：",
    bridgeStep1: "① 在 Chrome / Edge 加载本仓库的 extension/ 目录（开发者模式 → 加载已解压扩展）",
    bridgeStep2: "② 打开你的 itch.io Edit game 或 New Devlog 网页",
    bridgeStep3: "③ 点击右上角 Kirino Ship Helper → 一键填入 → 肉眼核对后点 Save 即可！",
    copiedToast: "已复制到剪贴板",
    savedToast: "配置已保存",
    packedToast: "自动封装完成",
    remove: "移除",
  },
  en: {
    appName: "Kirino Ship",
    appTag: "itch.io Preflight · Packager · 1-Click Publisher",
    openConfig: "Open ship.toml",
    saveConfig: "Save Config",
    loadDemo: "Load Kirino Go Sample",
    step1Title: "1. Store Page & Devlog",
    step1Sub: "Live 100-char meter · HTML preview",
    step2Title: "2. Builds & Channels",
    step2Sub: "Linux AppImage / WebGL auto-wrap",
    step3Title: "3. Preflight Audit",
    step3Sub: "S01–S14 itch.io rules",
    step4Title: "4. Push & Browser Fill",
    step4Sub: "butler push + Chrome Helper",
    freeBadge: "100% Free & MIT",
    localBadge: "Zero Passwords · Local",
    itchUser: "itch.io Username",
    itchProject: "Project URL Slug",
    version: "Release Version",
    gameTitle: "Game / Tool Title",
    classification: "Classification",
    tagline: "Short Description (Tagline)",
    taglineHintOk: "Crisp length — displays cleanly on itch.io browse cards",
    taglineHintOver: "Exceeds itch.io's 100-char limit! Trim before submitting",
    descriptionHtml: "Store Page Description (HTML)",
    editMode: "Edit HTML",
    previewMode: "Live Preview",
    devlogSection: "Release Devlog",
    devlogTitle: "Devlog Title",
    devlogKind: "Category",
    devlogBody: "Devlog Body (Markdown)",
    assetsSection: "Cover, Banner & Screenshots",
    coverLabel: "Cover Image (630×500 recommended)",
    bannerLabel: "Banner Image (960×280 recommended)",
    screenshotsLabel: "Screenshots (one path per line, 3–6 recommended)",
    addChannel: "Add Channel",
    autoPackAll: "Auto-Pack Wrapped Builds",
    channelName: "Stable Channel Name (no version)",
    channelPlatform: "Platform",
    channelSource: "Local File or Folder Path",
    channelDisplay: "itch.io Display Name",
    channelWrap: "Auto-Wrap Mode",
    wrapNone: "Push as-is",
    wrapAppimage: "Auto-wrap Linux itch-ready ZIP (.itch.toml + 0755 FUSE fallback)",
    wrapWebgl: "Auto-fix WebGL ZIP (root index.html + strip .DS_Store)",
    manualWebOnly: "Manual web download only (.deb / .rpm)",
    versionlessTip: "Tip: Keep version numbers OUT of channel names (e.g. `windows-desktop` instead of `win-v0.8`). itch.io permanently preserves your Display Name & OS checkboxes across future updates!",
    runPreflight: "Re-Run Preflight",
    shippableReady: "All core checks passed — ready to ship!",
    shippableBlocked: "Blocking issues detected — review before shipping",
    filterAll: "All Checks",
    filterIssues: "Warnings & Errors Only",
    butlerCardTitle: "Differential Build Push (Official butler CLI)",
    butlerDetected: "Local butler CLI ready",
    butlerMissing: "butler CLI not installed (copy commands or export GitHub Actions CI instead)",
    directPushMode: "Direct Push",
    copyCmdMode: "Copy Commands",
    dryRunLabel: "Dry run (validate without uploading)",
    pushAllNow: "Push All Channels via butler",
    copyAllCmds: "Copy All butler Commands",
    ciGenBtn: "Generate GitHub Actions CI Workflow",
    ciModalTitle: "Zero-Touch GitHub Actions Workflow (.github/workflows/ship-itch.yml)",
    ciModalDesc: "Add BUTLER_API_KEY once to GitHub Repo Secrets — every future release pushes all channels to itch.io automatically.",
    copyYaml: "Copy YAML",
    bridgeCardTitle: "1-Click Store Form Fill (Chrome / Edge Extension)",
    bridgeDesc: "Never stores passwords or touches captchas: enable the local bridge, open your logged-in itch.io Edit page, and click Kirino Ship Helper to fill Title, Tagline, HTML & Devlog!",
    bridgeOn: "Local Bridge Live (127.0.0.1:47891)",
    bridgeOff: "Start Local Bridge",
    exportPayloadBtn: "Export kirino-ship-payload.json",
    bridgeStepsTitle: "30-second web listing update:",
    bridgeStep1: "1. Load `extension/` unpacked in Chrome/Edge (`chrome://extensions` → Developer mode)",
    bridgeStep2: "2. Open your itch.io Edit Game or New Devlog tab",
    bridgeStep3: "3. Click Kirino Ship Helper → Fill → visually review & click Save!",
    copiedToast: "Copied to clipboard",
    savedToast: "Configuration saved",
    packedToast: "Auto-pack completed",
    remove: "Remove",
  },
  ja: {
    appName: "Kirino Ship",
    appTag: "itch.io 事前検査・自動梱包・公開ツール",
    openConfig: "ship.toml を開く",
    saveConfig: "設定を保存",
    loadDemo: "Kirino Go サンプル読込",
    step1Title: "1. ストア情報と Devlog",
    step1Sub: "100文字チェッカー・HTMLプレビュー",
    step2Title: "2. ビルドとチャンネル",
    step2Sub: "AppImage / WebGL 自動梱包",
    step3Title: "3. 公開前チェック",
    step3Sub: "S01–S14 自動監査",
    step4Title: "4. 一括プッシュ＆入力補助",
    step4Sub: "butler 送信 + Chrome 拡張",
    freeBadge: "100% 無料・MIT",
    localBadge: "パスワード不要・ローカル",
    itchUser: "itch.io ユーザー名",
    itchProject: "プロジェクト Slug",
    version: "バージョン",
    gameTitle: "作品タイトル",
    classification: "カテゴリ",
    tagline: "短い紹介文 (Tagline)",
    taglineHintOk: "最適な文字数です（カード表示でも途切れません）",
    taglineHintOver: "100文字を超過しています！短縮してください",
    descriptionHtml: "ストア詳細説明 (HTML)",
    editMode: "HTML 編集",
    previewMode: "プレビュー",
    devlogSection: "リリース Devlog",
    devlogTitle: "Devlog タイトル",
    devlogKind: "種別",
    devlogBody: "本文 (Markdown)",
    assetsSection: "カバー・バナー・スクリーンショット",
    coverLabel: "カバー画像（推奨 630×500）",
    bannerLabel: "バナー画像（推奨 960×280）",
    screenshotsLabel: "スクリーンショット（1行1パス・3〜6枚推奨）",
    addChannel: "チャンネル追加",
    autoPackAll: "自動梱包を実行",
    channelName: "固定チャンネル名（バージョン抜き）",
    channelPlatform: "プラットフォーム",
    channelSource: "ローカルビルドのパス",
    channelDisplay: "itch.io 表示名 (Display Name)",
    channelWrap: "自動梱包モード",
    wrapNone: "そのまま送信",
    wrapAppimage: "Linux itch対応 ZIP 化（.itch.toml + FUSE回避）",
    wrapWebgl: "WebGL ZIP 修復（ルート index.html + 不要ファイル除去）",
    manualWebOnly: "Web手動ダウンロード用 (.deb / .rpm)",
    versionlessTip: "コツ：チャンネル名にバージョンを含めないことで、次回以降の更新でも Display Name と OS 設定が自動維持されます。",
    runPreflight: "再チェック",
    shippableReady: "主要チェック合格・公開準備完了",
    shippableBlocked: "修正が必要なエラーがあります",
    filterAll: "すべて",
    filterIssues: "警告・エラーのみ",
    butlerCardTitle: "差分ビルド送信（公式 butler CLI）",
    butlerDetected: "ローカル butler 検出済み",
    butlerMissing: "butler 未検出（コマンドコピーまたは CI 生成を利用可能）",
    directPushMode: "直接プッシュ",
    copyCmdMode: "コマンドコピー",
    dryRunLabel: "ドライラン（アップロードせず検証）",
    pushAllNow: "全チャンネルを butler で送信",
    copyAllCmds: "全 butler コマンドをコピー",
    ciGenBtn: "GitHub Actions 自動公開 YAML 生成",
    ciModalTitle: "GitHub Actions 自動公開ワークフロー (.github/workflows/ship-itch.yml)",
    ciModalDesc: "BUTLER_API_KEY を一度登録すれば、以降のリリースで全チャンネルが自動送信されます。",
    copyYaml: "YAML をコピー",
    bridgeCardTitle: "1クリック入力補助（Chrome / Edge 拡張連携）",
    bridgeDesc: "ローカルブリッジを有効にし、ログイン済みの itch.io 編集画面で拡張機能を押すだけでタイトル・紹介文・HTML・Devlog を自動入力します。",
    bridgeOn: "ローカルブリッジ稼働中 (127.0.0.1:47891)",
    bridgeOff: "ローカルブリッジを開始",
    exportPayloadBtn: "kirino-ship-payload.json 出力",
    bridgeStepsTitle: "30秒でページ更新：",
    bridgeStep1: "① Chrome/Edge に `extension/` フォルダを読み込む",
    bridgeStep2: "② itch.io の Edit game または New Devlog を開く",
    bridgeStep3: "③ Kirino Ship Helper で自動入力し、確認後 Save！",
    copiedToast: "クリップボードにコピーしました",
    savedToast: "設定を保存しました",
    packedToast: "自動梱包が完了しました",
    remove: "削除",
  },
  ko: {
    appName: "Kirino Ship",
    appTag: "itch.io 사전 점검 · 자동 패키징 · 원클릭 배포",
    openConfig: "ship.toml 열기",
    saveConfig: "설정 저장",
    loadDemo: "Kirino Go 샘플 불러오기",
    step1Title: "1. 스토어 정보 및 Devlog",
    step1Sub: "100자 실시간 체크 · HTML 미리보기",
    step2Title: "2. 빌드 및 채널",
    step2Sub: "AppImage / WebGL 자동 패키징",
    step3Title: "3. 출시 전 자동 점검",
    step3Sub: "S01–S14 규칙 검증",
    step4Title: "4. 원클릭 푸시 및 웹 자동 입력",
    step4Sub: "butler 푸시 + Chrome 도우미",
    freeBadge: "100% 무료 · MIT",
    localBadge: "비밀번호 없음 · 로컬",
    itchUser: "itch.io 사용자명",
    itchProject: "프로젝트 URL 슬러그",
    version: "배포 버전",
    gameTitle: "게임 / 툴 이름",
    classification: "분류",
    tagline: "한 줄 소개 (Tagline)",
    taglineHintOk: "적절한 길이입니다 (카드에서 잘리지 않음)",
    taglineHintOver: "100자 제한을 초과했습니다! 줄여주세요",
    descriptionHtml: "스토어 상세 설명 (HTML)",
    editMode: "HTML 편집",
    previewMode: "실시간 미리보기",
    devlogSection: "업데이트 로그 (Devlog)",
    devlogTitle: "Devlog 제목",
    devlogKind: "카테고리",
    devlogBody: "본문 (Markdown)",
    assetsSection: "커버 · 배너 · 스크린샷",
    coverLabel: "커버 이미지 (630×500 권장)",
    bannerLabel: "배너 이미지 (960×280 권장)",
    screenshotsLabel: "스크린샷 (한 줄에 하나, 3~6장 권장)",
    addChannel: "채널 추가",
    autoPackAll: "자동 패키징 실행",
    channelName: "고정 채널명 (버전 제외)",
    channelPlatform: "플랫폼",
    channelSource: "로컬 빌드 경로",
    channelDisplay: "itch.io 표시 이름 (Display Name)",
    channelWrap: "자동 패키징 모드",
    wrapNone: "그대로 푸시",
    wrapAppimage: "Linux itch용 ZIP 자동 래핑 (.itch.toml + FUSE 폴백)",
    wrapWebgl: "WebGL ZIP 자동 수정 (루트 index.html + 불필요 파일 제거)",
    manualWebOnly: "웹 수동 설치 전용 (.deb / .rpm)",
    versionlessTip: "팁: 채널 이름에 버전을 넣지 않으면 다음 업데이트 때도 Display Name과 OS 체크가 그대로 유지됩니다.",
    runPreflight: "다시 점검",
    shippableReady: "핵심 점검 통과 · 출시 준비 완료",
    shippableBlocked: "해결이 필요한 오류가 있습니다",
    filterAll: "전체",
    filterIssues: "경고/오류만",
    butlerCardTitle: "차등 빌드 푸시 (공식 butler CLI)",
    butlerDetected: "로컬 butler 감지됨",
    butlerMissing: "butler 미설치 (명령 복사 또는 GitHub Actions 생성 가능)",
    directPushMode: "직접 푸시",
    copyCmdMode: "명령어만 복사",
    dryRunLabel: "드라이 런 (업로드 없이 검증)",
    pushAllNow: "모든 채널 butler로 푸시",
    copyAllCmds: "모든 butler 명령 복사",
    ciGenBtn: "GitHub Actions 자동 배포 YAML 생성",
    ciModalTitle: "GitHub Actions 무인 배포 워크플로 (.github/workflows/ship-itch.yml)",
    ciModalDesc: "GitHub Secrets에 BUTLER_API_KEY를 한 번만 넣으면 이후 모든 릴리스가 자동 푸시됩니다.",
    copyYaml: "YAML 복사",
    bridgeCardTitle: "스토어 문구 1초 자동 입력 (Chrome / Edge 확장)",
    bridgeDesc: "로컬 브리지를 켜고 로그인된 itch.io 편집 페이지에서 확장을 클릭하면 제목, 한 줄 소개, HTML, Devlog를 바로 채워줍니다.",
    bridgeOn: "로컬 브리지 연결됨 (127.0.0.1:47891)",
    bridgeOff: "로컬 브리지 켜기",
    exportPayloadBtn: "kirino-ship-payload.json 내보내기",
    bridgeStepsTitle: "30초 웹 업데이트:",
    bridgeStep1: "① Chrome/Edge에서 `extension/` 폴더를 압축 해제된 확장으로 로드",
    bridgeStep2: "② itch.io Edit game 또는 New Devlog 페이지 열기",
    bridgeStep3: "③ Kirino Ship Helper로 자동 입력 후 확인하고 Save 클릭!",
    copiedToast: "클립보드에 복사되었습니다",
    savedToast: "설정이 저장되었습니다",
    packedToast: "자동 패키징 완료",
    remove: "삭제",
  },
};
