const messages = {
  rename: ["Переименовать", "Rename"],
  newFileName: ["Новое имя", "New name"],
  recycle: ["Удалить в Корзину", "Move to Recycle Bin"],
  recyclePrompt: ["Переместить «{name}» в Корзину?", "Move “{name}” to the Recycle Bin?"],
  invalidFilePath: ["Недопустимый путь к файлу или папке.", "Invalid file or folder path."],
  invalidFileName: ["Недопустимое имя файла или папки.", "Invalid file or folder name."],
  moveColumn: ["Перетащите заголовок или нажмите Alt + ←/→, чтобы поменять колонки местами", "Drag the header or press Alt + ←/→ to swap columns"],
  resizeColumn: ["Изменить ширину колонки", "Resize column"],
  share: ["Доля", "Share"],
  itemTotal: ["Элементы", "Items"],
  applications: ["Приложения", "Applications"],
  searchApps: ["Поиск приложений", "Search applications"],
  refresh: ["Обновить", "Refresh"],
  remeasure: ["Пересчитать размеры", "Recalculate sizes"],
  orphans: ["Папки без приложений", "Orphaned folders"],
  quarantine: ["Карантин", "Quarantine"],
  name: ["Название", "Name"],
  fileName: ["Имя", "Name"],
  version: ["Версия", "Version"],
  size: ["Размер", "Size"],
  installed: ["Установлено", "Installed"],
  registryEstimate: ["Оценка из реестра Windows", "Windows registry estimate"],
  relatedSize: ["Размер папки установки и связанных данных", "Installation folder and related data size"],
  folderSize: ["Размер папки установки", "Installation folder size"],
  recentTip: ["Установлено за последние 7 дней", "Installed in the last 7 days"],
  recent: ["Новое", "New"],
  noApps: ["Приложения не найдены", "No applications found"],
  measuring: ["Измеряем папки приложений…", "Measuring application folders…"],
  measureError: ["Не удалось измерить размеры", "Could not measure sizes"],
  details: ["Сведения о приложении", "Application details"],
  publisher: ["Издатель", "Publisher"],
  installFolder: ["Папка установки", "Installation folder"],
  sizeWithData: ["Размер с учётом связанных данных", "Size including related data"],
  registrySize: ["Размер по данным реестра", "Registry-reported size"],
  scope: ["Область установки", "Installation scope"],
  sizeContents: ["Что входит в размер", "What counts toward the size"],
  install: ["Установка", "Installation"],
  relatedFiles: ["Связанные файлы", "Related files"],
  measuringDetails: ["Измеряем папки и связанные файлы…", "Measuring folders and related files…"],
  registryPaths: ["Windows сообщает общую оценку без списка путей.", "Windows reports an estimate without listing paths."],
  noSizePaths: ["Учтённые пути отсутствуют.", "No paths were included."],
  uninstall: ["Деинсталляция", "Uninstall"],
  forceRemoval: ["Принудительное удаление", "Force removal"],
  chooseApp: ["Выберите приложение", "Select an application"],
  drives: ["Диски", "Drives"],
  volume: ["Том", "Volume"],
  scan: ["Сканировать", "Scan"],
  view: ["Представление", "View"],
  tree: ["Дерево", "Tree"],
  largeFiles: ["Крупные файлы", "Large files"],
  largeFolders: ["Крупные папки", "Large folders"],
  duplicates: ["Дубликаты", "Duplicates"],
  search: ["Поиск", "Search"],
  searchVolume: ["Поиск по тому", "Search volume"],
  find: ["Найти", "Find"],
  used: ["Занято", "Used"],
  free: ["Свободно", "Free"],
  total: ["Всего", "Total"],
  files: ["Файлы", "Files"],
  folders: ["Папки", "Folders"],
  parentFolder: ["Родительская папка", "Parent folder"],
  showMore: ["Показать ещё", "Show more"],
  empty: ["Элементов нет", "No items"],
  map: ["Карта размеров", "Treemap"],
  otherUsed: ["Прочее занятое", "Other used space"],
  other: ["Прочее", "Other"],
  close: ["Закрыть", "Close"],
  timedOut: ["Время ожидания истекло", "The uninstaller timed out"],
  stillInstalled: ["Приложение всё ещё числится установленным", "The application is still listed as installed"],
  uninstallerFinished: ["Деинсталлятор завершил работу", "The uninstaller has finished"],
  exitCode: ["Код выхода:", "Exit code:"],
  restore: ["Восстановить", "Restore"],
  noLeftovers: ["Остатки не найдены", "No leftovers found"],
  cancel: ["Отмена", "Cancel"],
  deleteWithoutRestore: ["Удалить без восстановления", "Delete permanently"],
  permanentRemovalPrompt: ["Будет удалено элементов: {count}. Восстановить их через Winox Cleaner будет невозможно.", "Items to delete: {count}. Winox Cleaner will not be able to restore them."],
  toQuarantine: ["В карантин", "Move to quarantine"],
  loading: ["Загрузка…", "Loading…"],
  ready: ["Готово", "Ready"],
  preparing: ["Подготовка…", "Preparing…"],
  chooseVolume: ["Выберите том для сканирования", "Select a volume to scan"],
  report: ["Результат операции", "Operation result"],
  uninstallAndScan: ["Деинсталляция и поиск остатков", "Uninstall and scan for leftovers"],
  startUninstall: ["Начать деинсталляцию", "Start uninstall"],
  restoreItems: ["Восстановить элементы", "Restore items"],
  selectedCount: ["Выбрано элементов: {count}", "Selected items: {count}"],
  move: ["Переместить", "Move"],
  openInWinox: ["Откройте интерфейс в приложении Winox.", "Open this interface in the Winox desktop app."],
  countOf: ["{shown} из {total}", "{shown} of {total}"],
  itemCount: ["Элементов: {count}", "Items: {count}"],
  resultCount: ["Результатов: {count}", "Results: {count}"],
  language: ["Язык", "Language"],
  uninstallPrompt: ["После деинсталляции «{name}» Winox проверит файлы, папки и реестр. Найденные остатки можно будет выбрать и переместить в карантин.", "After uninstalling “{name}”, Winox will check files, folders, and the registry. You can select any leftovers to move to quarantine."],
  restorePrompt: ["Восстановить элементы сеанса {session}?", "Restore items from session {session}?"],
  forceHelp: ["Выберите файлы, папки и записи реестра. Их можно переместить в карантин или удалить без восстановления.", "Select files, folders, and registry entries to move to quarantine or delete permanently."],
  readNtfs: ["Читаем таблицу файлов NTFS…", "Reading the NTFS file table…"],
  readApps: ["Читаем список приложений…", "Reading installed applications…"],
  scanLeftovers: ["Ищем остатки приложения…", "Scanning for application leftovers…"],
  waitUninstaller: ["Ожидаем завершения деинсталлятора…", "Waiting for the uninstaller…"],
  moving: ["Перемещаем выбранные элементы в карантин…", "Moving selected items to quarantine…"],
  restoring: ["Восстанавливаем элементы из карантина…", "Restoring items from quarantine…"],
  scanOrphans: ["Ищем папки без связанного приложения…", "Looking for orphaned folders…"],
  parseDisk: ["Разбираем отчёт о файлах и папках…", "Reading the file and folder report…"],
  buildMap: ["Строим карту размеров…", "Building the treemap…"],
};

const preferenceKey = 'winox-language';
const systemLanguage = navigator.language.startsWith('ru') ? 'ru' : 'en';
const savedLanguage = localStorage.getItem(preferenceKey);
const initialLanguage = ['ru', 'en'].includes(savedLanguage) ? savedLanguage : systemLanguage;
let language = $state(initialLanguage);

document.documentElement.lang = initialLanguage;

export function getLanguage() {
  return language;
}

export function setLanguage(value) {
  language = value;
  document.documentElement.lang = value;
  localStorage.setItem(preferenceKey, value);
}

export function t(key, values = {}) {
  const message = messages[key]?.[language === 'ru' ? 0 : 1] ?? key;
  return message.replace(/\{(\w+)\}/g, (match, name) => values[name] ?? match);
}

const backendMessages = new Map(Object.values(messages).map(([ru, en]) => [ru, en]));

const diagnosticPrefixes = [
  ['Модуль недоступен.', 'The utility is unavailable.'],
  ['Выберите доступный том Windows.', 'Select an available Windows volume.'],
  ['Действие недоступно в этом приложении Winox.', 'This action is unavailable in this application.'],
  ['Дождитесь завершения текущей операции.', 'Wait for the current operation to finish.'],
  ['Сначала просканируйте том.', 'Scan the volume first.'],
  ['Папка отсутствует в дереве тома.', 'The folder is missing from the volume tree.'],
  ['Некорректный идентификатор операции.', 'Invalid operation identifier.'],
  ['Сканирование отменено в запросе Windows.', 'The scan was canceled at the Windows prompt.'],
  ['Windows не предоставила mftree доступ к таблице файлов.', 'Windows denied mftree access to the file table.'],
  ['Том или папка недоступны. Выберите доступный NTFS-том.', 'The volume or folder is unavailable. Select an available NTFS volume.'],
  ['mftree вернула пустое дерево тома.', 'mftree returned an empty volume tree.'],
  ['Недопустимый путь временного файла.', 'Invalid temporary file path.'],
  ['Не удалось запустить mftree: ', 'Could not start mftree: '],
  ['Не удалось прочитать дерево NTFS: ', 'Could not read the NTFS tree: '],
  ['Не удалось открыть результат сканирования: ', 'Could not open the scan result: '],
  ['Сканирование завершилось с ошибкой mftree ', 'The scan ended with an mftree error '],
  ['Очистка отменена в запросе Windows.', 'Cleanup was canceled at the Windows prompt.'],
  ['Не удалось запустить очистку с правами администратора: ', 'Could not start cleanup as administrator: '],
  ['Очистка с правами администратора завершилась с кодом ', 'Cleanup as administrator exited with code '],
  ['Не удалось прочитать данные ', 'Could not read data from '],
  ['GitHub недоступен: не удалось разрешить имя github.com.', 'GitHub is unavailable: could not resolve github.com.'],
  ['Не удалось скачать или распаковать архив.', 'Could not download or extract the archive.'],
];

export function backendMessage(message) {
  if (Object.hasOwn(messages, message)) return t(message);
  if (language === 'ru') return message;

  let translated = backendMessages.get(message) ?? message;
  for (const [ru, en] of diagnosticPrefixes) {
    translated = translated.replace(ru, en);
  }
  return translated.replace(
    /Для работы без сети положите (.+?\.exe) рядом с приложением Winox\./,
    'To work offline, place $1 next to the Winox executable.',
  );
}
