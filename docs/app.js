// Every text of the page. Each one is [Arabic, English]. {lang} in a picture's path becomes ar or en.
window.APP = {
  name: "Flix Desk",
  repo: "Sattout-Flix/Flix-Desk",
  setup: "Flix-Desk-Setup.exe",
  version: "2.17.0",                      // shown until GitHub answers with the newest one
  accent: "#FF7A00",
  needs: ["ويندوز 11 (64 بت) · حوالي 19 ميغابايت · بلا إعلانات ولا حساب", "Windows 11 (64-bit) · about 19 MB · no ads, no account"],
  tagline: ["شكل ويندوز 11 من مكان واحد", "The look of Windows 11, from one place"],
  intro: [
    "غيّر شريط المهام وقائمة ابدأ وسطح المكتب كما تحب، ومعها مواقيت الصلاة والأذكار. ومشمش يعيش فيها كلها.",
    "Change the taskbar, the Start menu and the desktop your way, with prayer times and adhkar. And Mishmish lives in all of it."
  ],
  clocks: [                               // the looks as the program calls them
    ["glass", ["زجاج", "Glass"]], ["wave", ["زجاج متعرّج", "Wavy glass"]], ["neon", ["نيون", "Neon"]], ["flip", ["لوحتان", "Two panels"]],
    ["ring", ["حلقة اليوم", "Ring of the day"]], ["analog", ["عقارب", "Hands"]], ["dots", ["نقاط", "Dots"]]
  ],
  clocksSaid: ["هذه ساعة البرنامج نفسها. جرّب شكلًا ولونًا:", "This is the program's own clock. Try a look and a color:"],
  notchi: {
    said: ["هذا نوتشي. في البرنامج يعرض الموسيقى والصلاة والطقس والمهام وغيرها.", "This is Notchi. In the program it shows music, prayers, the weather, tasks and more."],
    eyes: ["اختر عينيه", "Choose its eyes"],
    kinds: [["pill", ["نوتشي", "Notchi"]], ["dots", ["نقاط", "Dots"]], ["round", ["مدوّرة", "Round"]], ["shiny", ["لامعة", "Shiny"]], ["smile", ["سعيدة", "Smiling"]], ["cat", ["قطة", "Cat"]], ["robot", ["روبوت", "Robot"]], ["one", ["عين واحدة", "One eye"]]]
  },
  pet: {
    title: ["تعرّف على مشمش", "Meet Mishmish"],
    lead: ["كائن صغير من فرو يعرف أين نوافذك وشريط المهام، ويعيش فوقها. تشغّله متى أردت من صفحته.", "A small furry creature that knows where your windows and your taskbar are, and lives on them. Turn it on whenever you like, at its page."],
    items: [
      [["يومه", "Its day"], ["يجلس على نوافذك، ويرقص مع أغانيك، ويدق على الشاشة حين يصل إشعار.", "It sits on your windows, dances to your songs, and knocks on the screen when a notification comes."], "pet-day"],
      [["أشكاله", "Its looks"], ["11 شكلًا جاهزًا و40 طقمًا، وخزانة من 204 قطع تلبسه منها ما تريد.", "Eleven ready-made looks, 40 outfits, and a wardrobe of 204 pieces to dress it from."], "pet-looks"],
      [["يكبر معك", "It grows old"], ["يطول شعره ويتسخ فروه ويحتاج إليك كل يومين أو ثلاثة. ويشيب، ويمشي بعكاز.", "Its fur grows and gets dusty, and it needs you every two or three days. It turns white, and walks with a cane."], "pet-old"],
      [["غرفته", "Its room"], ["ينام في نوتشي حين يتعب، وفي نافذته طقس مدينتك.", "It sleeps in Notchi when it is tired, with the weather of your city in the window."], "pet-room"]
    ]
  },
  clips: [                                // one of its moments each, playing while it is on the screen
    ["thobe", 188, 240, ["يلبس ما تختاره", "Wears what you choose"], ["ثوب أو بدلة أو زي بطل خارق.", "A thobe, a suit or a superhero's cape."]],
    ["wizard", 238, 260, ["له مزاجه", "Has moods of its own"], ["يخرج عصاه السحرية حين لا تتوقع.", "Out comes the magic wand when you least expect it."]],
    ["juggle", 183, 240, ["يلعب وحده", "Plays by itself"], ["ولا يحتاج إليك ليتسلّى.", "And needs nobody to have fun."]]
  ],
  tour: {
    title: ["جولة في البرنامج", "A look inside"],
    items: [
      [["سطح المكتب", "The desktop"], ["ساعة بـ 22 شكلًا، والتاريخ الهجري والميلادي، ومواقيت الصلاة والأذكار وآية وحديث، على خلفيتك وتحت نوافذك.", "A clock in 22 looks, the Hijri and Gregorian date, prayer times, adhkar, a verse and a hadith, on your wallpaper and under your windows."], "desktop"],
      [["نوتشي", "Notchi"], ["في أعلى الشاشة. قرّب الماوس منه فيفتح: الموسيقى وكلماتها، والصلاة والطقس والمهام والتذكيرات، ورف لما نسخته.", "At the top of the screen. Move the pointer to it and it opens: music with its lyrics, prayers, weather, tasks, reminders, and a shelf for what you copied."], "notchi"],
      [["شريط المهام", "Taskbar"], ["ارتفاعه وحجم أيقوناته ولونه وشفافيته بالبكسل، والبرامج في الوسط إن أردت.", "Its height, icon size, color and transparency to the pixel, with the programs in the middle if you like."], "taskbar"],
      [["شريط الأيقونات", "Dock"], ["على أي حافة من الشاشة. اسحب إليه برنامجًا أو مجلدًا، وتكبر الأيقونات تحت الماوس.", "At any edge of the screen. Drag a program or a folder onto it, and the icons grow under the mouse."], "dock"],
      [["لوحة التحكم", "Control center"], ["أزرار زجاجية بدل الإعدادات السريعة، ومنها تختار الشبكة والسماعة ومخرج الصوت.", "Glass tiles in place of quick settings, where you choose the network, the headset and where the sound comes out."], "control"],
      [["البطاريات", "Batteries"], ["بطارية الماوس ولوحة المفاتيح والسماعة ويد اللعب على شريط المهام، مع تنبيه قبل أن تفرغ.", "Your mouse, keyboard, headset and controller on the taskbar, with a warning when one runs low."], "battery"],
      [["الألوان", "Colors"], ["ستة ألوان أو لون من اختيارك، يتلوّن به البرنامج كله، داكنًا أو فاتحًا.", "Six colors or one of your own for the whole program, dark or light."], "colors"]
    ]
  },
  factsTitle: ["باختصار", "At a glance"],
  facts: [                                // [number, title, one line, chips: [[Arabic, English], color]]
    ["12", ["قسمًا في برنامج واحد", "parts in one program"], ["لكل قسم زر تشغيل، فتأخذ ما يعجبك وتترك الباقي.", "Each has its own switch: take what you like and leave the rest."], [
      [["حجم شريط المهام", "Taskbar size"], "#4DA3FF"], [["شفافية شريط المهام", "Taskbar transparency"], "#9BD0FF"], [["قائمة ابدأ", "Start menu"], "#B57BFF"], [["الإشعارات", "Notifications"], "#FF5C8A"],
      [["مستكشف الملفات", "File Explorer"], "#FFC83D"], [["إعدادات ويندوز", "Windows Settings"], "#C7CEDB"], [["سطح المكتب", "Desktop"], "#38D5E8"],
      [["شريط الأيقونات", "Dock"], "#3DDC84"], [["لوحة التحكم", "Control center"], "#7C9CFF"], [["نوتشي", "Notchi"], "#FF9F45"],
      [["البطاريات", "Batteries"], "#5EE6C5"], [["مشمش", "Mishmish"], "#FFB085"]]],
    ["22", ["شكلًا للساعة", "looks for the clock"], ["منها ما يقف خلف جبال خلفيتك وأشجارها.", "Some stand behind the hills and trees of your own wallpaper."], []],
    ["51", ["شكلًا جاهزًا لويندوز", "ready-made themes"], ["من مجتمع Windhawk، لقائمة ابدأ والإشعارات والإعدادات.", "By the Windhawk community, for the Start menu, notifications and Settings."], []],
    ["0", ["إعلانات، ولا حاجة لحساب", "ads, and no account needed"], ["لا يُجمع عنك شيء، والكود مفتوح أمامك.", "Nothing about you is collected, and the code is open."], []]
  ],
  yours: {                                // what the page can show, and three switches that work on it
    title: ["على ذوقك، ومتى شئت", "Your way, whenever you like"],
    pray: [["صلاتك أمامك", "Prayers in view"], ["مواقيت مدينتك على سطح المكتب مع الأذكار وآية من القرآن، ونوتشي ينبّهك حين يحين الوقت.", "Your city's times on the desktop, with adhkar and a verse of the Quran. Notchi tells you when it is time."]],
    parts: [["خذ ما يعجبك فقط", "Take only what you like"], ["لكل قسم زر. جرّبها هنا على هذه الصفحة.", "Each part has a switch. Try these on this page."], [["clock", ["الساعة", "Clock"]], ["pet", ["مشمش", "Mishmish"]], ["notchi", ["نوتشي", "Notchi"]]]],
    quiet: [["هدوء وقت اللعب", "Quiet while you play"], ["يهدأ كل شيء أثناء الألعاب.", "Everything keeps still during games."]],
    back: [["ترجع متى شئت", "Go back any time"], ["من أيقونته بجانب الساعة، بضغطة واحدة يعود شكل ويندوز.", "From its icon by the clock, one press brings back Windows' own look."], ["إيقاف وإعادة شكل ويندوز", "Quit and restore Windows' look"], ["افتح Flix Desk", "Open Flix Desk"]]
  },
  flow: {
    title: ["ثلاث خطوات وتبدأ", "Three steps and you're in"],
    steps: [
      [["نزّله", "Download"], ["ملف واحد. قد يقول ويندوز إنه لا يعرفه، لأنه غير موقّع بشهادة مدفوعة. اضغط More info ثم Run anyway.", "One file. Windows may say it doesn't know it, because it isn't signed with a paid certificate. Press More info, then Run anyway."]],
      [["ثبّته", "Install"], ["اختر المجلد والاختصارات. لا يحتاج إلى صلاحيات مسؤول.", "Choose the folder and the shortcuts. It needs no administrator."]],
      [["اختر ما يعجبك", "Choose what you like"], ["شغّل الأقسام التي تريدها، واسحب القطع إلى مكانها على سطح المكتب.", "Turn on the parts you want, and drag the pieces to their places on the desktop."]]
    ]
  },
  faq: {
    title: ["أسئلة", "Questions"],
    items: [
      [["كيف أرجع إلى شكل ويندوز؟", "How do I go back to Windows' own look?"], ["اضغط «إيقاف وإعادة شكل ويندوز» من أيقونته بجانب الساعة، فيعود كل شيء كما كان. ويمكنك إيقاف كل قسم وحده.", "Press “Quit and restore Windows' look” in its icon by the clock and everything is as it was. Each part can be switched off by itself too."]],
      [["هل يثقل الجهاز؟", "Is it heavy?"], ["على جهازنا أخذ حوالي 46 ميغابايت من الذاكرة بدون مشمش. ومشمش يحتاج إلى أكثر ما دام على الشاشة.", "On our computer it took about 46 MB of memory without Mishmish, which needs more while it is on the screen."]],
      [["كيف تصلني النسخ الجديدة؟", "How do new versions reach me?"], ["يخبرك بالنسخة الجديدة، ولا ينزّل شيئًا قبل أن تضغط. وتبقى إعداداتك كما هي.", "It tells you of a new version and downloads nothing until you press. Your settings stay as they are."]],
      [["هل يرسل شيئًا عني؟", "Does it send anything about me?"], ["لا يجمع عنك شيئًا. يستعمل الإنترنت لما تشغّله فقط، كالطقس ومواقيت الصلاة وكلمات الأغاني، وقائمة المواقع كاملة في صفحة المشروع.", "It collects nothing about you. It goes online only for what you use, such as the weather, prayer times and lyrics; the whole list is on the project's page."]],
      [["كيف يغيّر شكل ويندوز؟", "How does it change Windows?"], ["يعدّل برامج ويندوز نفسها وهي تعمل، لأن ويندوز لا يوفّر طريقة أخرى. لذلك قد تشك فيه بعض برامج الحماية، والكود مفتوح لمن يريد أن يتأكد.", "It changes Windows' own programs while they run, because Windows offers no other way. So some antivirus programs may be wary of it, and the code is open for anyone who wants to check."]],
      [["ماذا يحدث بعد تحديث ويندوز؟", "What happens after a Windows update?"], ["إذا لم يعد قسم مناسبًا للنسخة الجديدة، يخبرك في نافذته، وتنتظر تحديثًا من Flix Desk.", "If a part no longer fits the new version, it says so in its window, until Flix Desk is updated."]],
      [["هل يعمل مع قارئ الشاشة؟", "Does it work with a screen reader?"], ["نافذة الإعدادات لا يقرؤها قارئ الشاشة بعد.", "Not the settings window yet."]],
      [["هل الملف مبني فعلًا من هذا الكود؟", "Is it really this code?"], ["كل إصدار يُبنى على GitHub من الكود المنشور، ومعه SHA256SUMS.txt وسجل موقّع لعملية البناء.", "Every release is built on GitHub from the published code, with SHA256SUMS.txt and a signed build record."]]
    ]
  },
  end: ["مشمش ينتظرك", "Mishmish is waiting"],
  endSaid: ["جرّبه، وإن لم يعجبك يعود شكل ويندوز بضغطة.", "Try it. If it isn't for you, Windows' own look is one press away."]
};
