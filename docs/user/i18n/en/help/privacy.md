---
title: Privacy
order: 1
description: "When Qingjian goes online, what it records on your device, what the runtime logs are for and how to turn them on or off, and how password fields and private input fields are handled."
---

Qingjian doesn't upload what you type. Pinyin conversion, dictionaries, learning and glosses all happen on your device. No account, no usage reporting.

## When it goes online

Only in these cases:

- **Checking for updates**: once a day, see below.
- **Opening Settings**: the lists of dictionaries, models and themes you can download are read from Gitee and GitHub, and pictures load as you browse themes; files are only downloaded after you click 下载 (Download) or 更新 (Update). These requests carry no account, device identifier or anything you've typed.
- **AI services**: off by default; when on, data goes straight from your device to the provider you entered, never through Qingjian. For what's sent, see [AI services](../cloud/index.md#What-gets-sent).
- **Voice input on Android**: while you speak, the audio is sent to the speech recognition service you entered; see [Android](../platforms/android.md#Voice-input).

### Checking for updates

Once a day, the macOS and Windows versions read the version list (a static file) from the official site qingjian.app. When there's a new version, it's announced in the input method menu (macOS), the right-click menu of the 中 / 英 icon on the taskbar (Windows) and the 关于 (About) page in Settings. The Android version reads it only when you open the Qingjian app, at most once a day, never while you type. Nothing is downloaded or installed automatically.
The request carries no account, device identifier or anything you've typed, only what any network request necessarily carries (your IP address and Qingjian's version number). The version list is digitally signed, and anything that fails verification is ignored.

Turn off 自动检查更新 (Check for updates automatically) under 设置 → 关于 (Settings → About) and it no longer checks online; 渠道 (Channel) lets you see only stable releases or betas too.

## What it records on your device

Everything is kept in Qingjian's data folder on your own computer, as text files you can open and read:

- **Settings**. The AI service key is stored separately and is readable only by your user account.
- **Typing habits**: words you've picked, words you've created, which words go together, remembered English words and accepted corrections; see [Typing habits](../personalize/habits.md).
- **Vocabulary book**: glosses you've seen, with the matching Chinese and example sentences; see [Vocabulary book](../learning/vocabulary.md). You can turn off 记录生词本 (Record to vocabulary book) in 设置 → 生词本 (Settings → Vocabulary book) and clear what's recorded.
- **Statistics**: hourly character counts, keystrokes and so on — numbers only; see [Statistics](../learning/statistics.md).
- **Glosses filled in by AI** and AI service usage (numbers only).
- **Runtime logs**: off by default, see below.
- Dictionaries, code tables, themes and schemes you've imported.

For the folder location and what each file contains, see [Data files and logs](../advanced/data-files.md); to delete everything, see [Uninstalling](uninstall.md).

## Contacts on Android

Off by default. After you turn on 通讯录里的名字 (Names from contacts) under 设置 → 词库 (Settings → Dictionaries) and allow access to contacts, Qingjian reads your contacts' names, phone numbers and email addresses and keeps them only in the input method's memory, never in files and never uploaded:

- committing a name of two or more characters from your contacts doesn't learn typing habits; single-character names (妈) are common characters and are learned as usual;
- names of two or more characters aren't sent to AI services (they're removed from the local candidates that cloud prediction includes);
- turning the switch off clears the names from the keyboard.

## Password fields and private input fields

In password fields, and in input fields an app declares private (such as a browser's private window):

- typing habits aren't learned and nothing goes into the vocabulary book;
- nothing is sent to AI services;
- in password fields no candidates are shown and keys go straight to the app.

Whether private input fields are recognized on Linux depends on the app and the Fcitx version; see [Linux](../platforms/linux.md#Differences-from-the-desktop-versions).

## Runtime logs

Off by default. To troubleshoot a problem, turn them on under 设置 → 高级 → 运行日志 (Settings → Advanced → Run log), or 数据 → 日志 (Data → Logs) in the Qingjian app on Android. They're stored only on your device, one file per day, kept for 7 days:

- **简略 (Brief)**: only counts such as which app you're typing in, how many keys each composition took and how many characters were committed, not what you type;
- **详细 (Verbose)**: each keystroke, including what you type. Please turn it off when you're done troubleshooting. Android has only this level, and also notes why Qingjian last stopped (a crash, cleared by the system and so on).

Earlier versions also wrote an input log (`records/input-log.jsonl` in Qingjian's data folder). That feature has been removed; a leftover file is no longer used and can be deleted.
For how to attach logs when reporting a problem, see [Reporting problems](feedback.md).
