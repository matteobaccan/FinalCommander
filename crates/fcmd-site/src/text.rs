//! The site's own words, in seven of the languages the program itself speaks.
//!
//! Only the chrome and the landing page are here. The long documents — the help, the
//! changelog, the survey of the other commanders — are the repository's own files and are in
//! English; a page that shows one says so in the reader's language rather than pretending.
//! Translating those is a job for whoever wants to read them, and the offer stands.

/// One language's strings. Every field is required: a half-translated site is worse than an
/// English one, because the reader cannot tell which half they are getting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text {
    /// The code the interface uses, and the `lang` attribute of the page.
    pub code: &'static str,
    /// What the language is called in itself, for the switcher.
    pub name: &'static str,
    pub tagline: &'static str,
    /// Three sentences: what it is, what it replaces, what it costs to try.
    pub pitch: &'static str,
    pub nav_features: &'static str,
    pub nav_replaces: &'static str,
    pub nav_commanders: &'static str,
    pub nav_changelog: &'static str,
    pub nav_download: &'static str,
    pub nav_source: &'static str,
    /// The name of the button that opens the navigation on a narrow screen. It is read out
    /// rather than drawn: what is drawn is three lines.
    pub nav_menu: &'static str,
    /// The links at the foot of a features page, to the page before and the page after.
    pub prev: &'static str,
    pub next: &'static str,
    /// The heading of the tree of the features, where it folds away on a narrow screen.
    pub contents: &'static str,
    /// The heading over the README's own summary, on the index of the features.
    pub overview: &'static str,
    /// Said above a document that is in English.
    pub in_english: &'static str,
    pub help_intro: &'static str,
    /// The seven chapters' names, in `HELP_PAGES` order. The chapters themselves are written
    /// in English and translated one at a time; a language that has no translation of a
    /// chapter yet still gets its own index and its own note saying what it is about to read.
    pub help_chapters: [&'static str; 7],
    pub shots_title: &'static str,
    /// The one thing the site asks of a reader: an idea, not a patch. The call to action on
    /// the landing page, and the reason the repository takes issues and not pull requests —
    /// `README.md` says the same at length.
    pub ideas: &'static str,
    /// The words on the link that opens the issue chooser, beside the sentence above.
    pub ideas_link: &'static str,
    pub footer: &'static str,
}

pub const LANGUAGES: [Text; 7] = [
    Text {
        code: "en",
        name: "English",
        tagline: "One file. Every system. Everything in it.",
        pitch: "FinalCommander is an orthodox file manager for the terminal: two panels, the \
                keys FAR Manager gave them, and no installer. One executable with no \
                dependencies carries the archiver, the SFTP and FTP and WebDAV client, the S3 \
                browser, the viewer that opens a forty-gigabyte log at once, the hex editor \
                with its assembler, the search across files and the editor that colours code. \
                Copy it onto Linux, macOS or Windows and it is the same program with the same \
                keys; `scp` it to a server and it works there too.",
        nav_features: "Features",
        nav_replaces: "What it replaces",
        nav_commanders: "The other commanders",
        nav_changelog: "Changelog",
        nav_download: "Download",
        nav_source: "Source",
        nav_menu: "Menu",
        prev: "Previous",
        next: "Next",
        contents: "Contents",
        overview: "At a glance",
        in_english: "This page is one of the repository's own documents, and it is in English.",
        help_intro: "The same pages `F1` shows inside the program, which are compiled into the \
                     executable and need nothing from this site.",
        help_chapters: ["Panels", "Files and archives", "Viewer", "Editor", "Servers and buckets", "Configuration", "About"],
        shots_title: "What it looks like",
        ideas: "I do not need your code. I need your ideas: open an issue with your idea and it goes into the next release.",
        ideas_link: "Open an issue",
        footer: "Drawn by the program itself, not photographed.",
    },
    Text {
        code: "it",
        name: "Italiano",
        tagline: "Un file. Ogni sistema. Tutto dentro.",
        pitch: "FinalCommander è un file manager ortodosso per il terminale: due pannelli, i \
                tasti che FAR Manager gli ha dato, nessun installatore. Un eseguibile solo, senza \
                dipendenze, che contiene l'archiviatore, il client SFTP, FTP e WebDAV, il \
                browser S3, il visualizzatore che apre un log da quaranta gigabyte \
                istantaneamente, l'editor esadecimale con il suo assemblatore, la ricerca nei \
                file e l'editor che colora il codice. Copialo su Linux, macOS o Windows ed è lo \
                stesso programma con gli stessi tasti; mandalo con `scp` su un server e \
                funziona anche lì.",
        nav_features: "Funzionalità",
        nav_replaces: "Cosa sostituisce",
        nav_commanders: "Gli altri commander",
        nav_changelog: "Novità",
        nav_download: "Scarica",
        nav_source: "Codice",
        nav_menu: "Menu",
        prev: "Precedente",
        next: "Successivo",
        contents: "Indice",
        overview: "In breve",
        in_english: "Questa pagina è un documento del repository, ed è in inglese.",
        help_intro: "Le stesse pagine che `F1` mostra dentro il programma: sono compilate \
                     nell'eseguibile e non hanno bisogno di questo sito.",
        help_chapters: ["I pannelli", "File e archivi", "Il visualizzatore", "L'editor", "Server e bucket", "Configurazione", "Che cos'è"],
        shots_title: "Com'è fatto",
        ideas: "Non mi serve il tuo codice, mi servono le tue idee: apri una issue con la tua idea e la inserisco nella prossima release.",
        ideas_link: "Apri una issue",
        footer: "Disegnato dal programma stesso, non fotografato.",
    },
    Text {
        code: "de",
        name: "Deutsch",
        tagline: "Eine Datei. Jedes System. Alles darin.",
        pitch: "FinalCommander ist ein orthodoxer Dateimanager für das Terminal: zwei \
                Fenster, die Tasten von FAR Manager, kein Installationsprogramm. Eine einzige \
                ausführbare Datei ohne Abhängigkeiten enthält das Archivprogramm, den \
                SFTP-, FTP- und WebDAV-Client, den S3-Browser, den Betrachter, der ein \
                vierzig Gigabyte großes Protokoll sofort öffnet, den Hex-Editor mit Assembler, \
                die Suche über Dateien hinweg und den Editor, der Code einfärbt. Kopieren Sie \
                sie auf Linux, macOS oder Windows: dasselbe Programm mit denselben Tasten — und \
                per `scp` auf einen Server kopiert läuft sie auch dort.",
        nav_features: "Funktionen",
        nav_replaces: "Was sie ersetzt",
        nav_commanders: "Die anderen Commander",
        nav_changelog: "Änderungen",
        nav_download: "Download",
        nav_source: "Quellcode",
        nav_menu: "Menü",
        prev: "Zurück",
        next: "Weiter",
        contents: "Inhalt",
        overview: "Auf einen Blick",
        in_english: "Diese Seite ist ein Dokument des Repositorys und auf Englisch.",
        help_intro: "Dieselben Seiten, die `F1` im Programm zeigt: Sie sind in die ausführbare \
                     Datei einkompiliert und brauchen diese Website nicht.",
        help_chapters: ["Die Panels", "Dateien und Archive", "Der Betrachter", "Der Editor", "Server und Buckets", "Konfiguration", "Worum es geht"],
        shots_title: "Wie es aussieht",
        ideas: "Ich brauche nicht deinen Code, ich brauche deine Ideen: öffne ein Issue mit deiner Idee, und sie kommt in die nächste Version.",
        ideas_link: "Ein Issue öffnen",
        footer: "Vom Programm selbst gezeichnet, nicht abfotografiert.",
    },
    Text {
        code: "es",
        name: "Español",
        tagline: "Un archivo. Cualquier sistema. Todo dentro.",
        pitch: "FinalCommander es un gestor de archivos ortodoxo para la terminal: dos \
                paneles, las teclas que les dio FAR Manager y ningún instalador. Un solo ejecutable \
                sin dependencias que lleva dentro el archivador, el cliente SFTP, FTP y \
                WebDAV, el navegador de S3, el visor que abre un registro de cuarenta \
                gigabytes al instante, el editor hexadecimal con su ensamblador, la búsqueda \
                entre archivos y el editor que colorea el código. Cópialo en Linux, macOS o \
                Windows y es el mismo programa con las mismas teclas; mándalo con `scp` a un \
                servidor y también funciona allí.",
        nav_features: "Funciones",
        nav_replaces: "Qué sustituye",
        nav_commanders: "Los otros commander",
        nav_changelog: "Cambios",
        nav_download: "Descargar",
        nav_source: "Código",
        nav_menu: "Menú",
        prev: "Anterior",
        next: "Siguiente",
        contents: "Índice",
        overview: "De un vistazo",
        in_english: "Esta página es un documento del repositorio y está en inglés.",
        help_intro: "Las mismas páginas que `F1` muestra dentro del programa: están compiladas \
                     en el ejecutable y no necesitan este sitio.",
        help_chapters: ["Los paneles", "Archivos y comprimidos", "El visor", "El editor", "Servidores y buckets", "Configuración", "Qué es esto"],
        shots_title: "Qué aspecto tiene",
        ideas: "No necesito tu código, necesito tus ideas: abre una issue con tu idea y entrará en la próxima versión.",
        ideas_link: "Abrir una issue",
        footer: "Dibujado por el propio programa, no fotografiado.",
    },
    Text {
        code: "fr",
        name: "Français",
        tagline: "Un fichier. Tous les systèmes. Tout dedans.",
        pitch: "FinalCommander est un gestionnaire de fichiers orthodoxe pour le terminal : \
                deux panneaux, les touches que FAR Manager leur a données, aucun installateur. \
                Un seul exécutable, sans dépendances, qui contient l'archiveur, le client \
                SFTP, FTP et WebDAV, le navigateur S3, la visionneuse qui ouvre un journal de \
                quarante gigaoctets d'un coup, l'éditeur hexadécimal et son assembleur, la \
                recherche à travers les fichiers et l'éditeur qui colore le code. Copiez-le sur \
                Linux, macOS ou Windows : c'est le même programme avec les mêmes touches — et \
                envoyé par `scp` sur un serveur, il y marche aussi.",
        nav_features: "Fonctionnalités",
        nav_replaces: "Ce qu'il remplace",
        nav_commanders: "Les autres commander",
        nav_changelog: "Nouveautés",
        nav_download: "Télécharger",
        nav_source: "Sources",
        nav_menu: "Menu",
        prev: "Précédent",
        next: "Suivant",
        contents: "Sommaire",
        overview: "En bref",
        in_english: "Cette page est un document du dépôt, et elle est en anglais.",
        help_intro: "Les mêmes pages que `F1` affiche dans le programme : elles sont compilées \
                     dans l'exécutable et n'ont pas besoin de ce site.",
        help_chapters: ["Les panneaux", "Fichiers et archives", "La visionneuse", "L'éditeur", "Serveurs et buckets", "Configuration", "Ce que c'est"],
        shots_title: "À quoi cela ressemble",
        ideas: "Je n'ai pas besoin de votre code, j'ai besoin de vos idées : ouvrez une issue avec votre idée et elle entrera dans la prochaine version.",
        ideas_link: "Ouvrir une issue",
        footer: "Dessiné par le programme lui-même, pas photographié.",
    },
    Text {
        code: "ru",
        name: "Русский",
        tagline: "Один файл. Любая система. Всё внутри.",
        pitch: "FinalCommander — ортодоксальный файловый менеджер для терминала: две панели, \
                клавиши FAR Manager и никакого установщика. Один исполняемый файл \
                без зависимостей содержит архиватор, клиент SFTP, FTP и WebDAV, браузер S3, \
                просмотрщик, который открывает журнал на сорок гигабайт мгновенно, \
                шестнадцатеричный редактор с ассемблером, поиск по файлам и редактор с \
                подсветкой кода. Скопируйте его на Linux, macOS или Windows — это та же \
                программа с теми же клавишами; отправьте через `scp` на сервер, и там он тоже \
                работает.",
        nav_features: "Возможности",
        nav_replaces: "Что он заменяет",
        nav_commanders: "Другие командеры",
        nav_changelog: "Изменения",
        nav_download: "Скачать",
        nav_source: "Исходники",
        nav_menu: "Меню",
        prev: "Назад",
        next: "Далее",
        contents: "Содержание",
        overview: "Коротко",
        in_english: "Эта страница — документ из репозитория, и она на английском.",
        help_intro: "Те же страницы, что `F1` показывает в программе: они вкомпилированы в \
                     исполняемый файл и этот сайт им не нужен.",
        help_chapters: ["Панели", "Файлы и архивы", "Просмотрщик", "Редактор", "Серверы и бакеты", "Настройки", "Что это такое"],
        shots_title: "Как это выглядит",
        ideas: "Мне нужен не ваш код, а ваши идеи: откройте issue со своей идеей, и она войдёт в следующий выпуск.",
        ideas_link: "Открыть issue",
        footer: "Нарисовано самой программой, а не снято с экрана.",
    },
    Text {
        code: "zh",
        name: "中文",
        tagline: "一个文件。任何系统。应有尽有。",
        pitch: "FinalCommander 是终端里的正统文件管理器：两个面板、FAR Manager 的按键，不需要安装程序。\
                一个没有任何依赖的可执行文件里装着压缩工具、SFTP/FTP/WebDAV 客户端、S3 浏览器、能瞬间打开四十 GB \
                日志的查看器、带汇编器的十六进制编辑器、跨文件搜索，以及会着色的代码编辑器。把它复制到 Linux、\
                macOS 或 Windows 上，都是同一个程序、同一套按键；用 `scp` 送到服务器上，在那里同样能用。",
        nav_features: "功能",
        nav_replaces: "它替代了什么",
        nav_commanders: "其他 commander",
        nav_changelog: "更新记录",
        nav_download: "下载",
        nav_source: "源码",
        nav_menu: "菜单",
        prev: "上一页",
        next: "下一页",
        contents: "目录",
        overview: "概览",
        in_english: "本页是仓库里的文档，内容为英文。",
        help_intro: "与程序里按 `F1` 看到的是同一批页面：它们编译进了可执行文件，并不依赖这个网站。",
        help_chapters: ["两个面板", "文件与压缩包", "查看器", "编辑器", "服务器与存储桶", "配置", "这是什么"],
        shots_title: "界面是什么样",
        ideas: "我需要的不是你的代码，而是你的想法：带着想法开一个 issue，它会进入下一个版本。",
        ideas_link: "开一个 issue",
        footer: "由程序自己绘制，而非截图。",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_one_entry_per_interface_language_and_none_is_empty() {
        // The same seven the program itself speaks, in the same order as its catalogues.
        let codes: Vec<&str> = LANGUAGES.iter().map(|t| t.code).collect();
        assert_eq!(codes, ["en", "it", "de", "es", "fr", "ru", "zh"]);
        assert_eq!(LANGUAGES[0].code, "en");
        assert_eq!(LANGUAGES[1].name, "Italiano");

        for text in LANGUAGES {
            // A half-translated site is worse than an English one: the reader cannot tell
            // which half they are getting. So every field of every language is filled in.
            for (field, value) in [
                ("name", text.name),
                ("tagline", text.tagline),
                ("pitch", text.pitch),
                ("nav_features", text.nav_features),
                ("nav_replaces", text.nav_replaces),
                ("nav_commanders", text.nav_commanders),
                ("nav_changelog", text.nav_changelog),
                ("nav_download", text.nav_download),
                ("nav_source", text.nav_source),
                ("in_english", text.in_english),
                ("prev", text.prev),
                ("next", text.next),
                ("contents", text.contents),
                ("overview", text.overview),
                ("help_intro", text.help_intro),
                ("shots_title", text.shots_title),
                ("ideas", text.ideas),
                ("ideas_link", text.ideas_link),
                ("footer", text.footer),
            ] {
                assert!(!value.trim().is_empty(), "{}: {field} is empty", text.code);
            }
        }
    }

    #[test]
    fn the_pitch_says_what_it_is_in_every_language() {
        // Not a translation check — nobody can test that here — but the one thing that would
        // show a copy-and-paste slip: every pitch names the program's own promise, which is
        // the same word in all seven.
        for text in LANGUAGES {
            assert!(
                text.pitch.contains("FinalCommander"),
                "{}: the pitch does not name the program",
                text.code
            );
            assert!(text.pitch.len() > 200, "{}: the pitch is a stub", text.code);
        }
    }
}
