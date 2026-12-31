// Writes the pages of docs/ from README.md and README.fa.md, so the guide is written once. Each "##" heading is a page.
// Code blocks for Go, Rust, and PHP that follow each other become one block, and the reader chooses the language.
const fs = require("fs");
const path = require("path");
const hljs = require("highlight.js");
const { marked } = require("marked");

const docs = path.join(__dirname, "../../docs");
const name = "laravel-pardakht";
const repo = path.join(__dirname, "../..");
const site = `https://spirket.github.io/${name}/`;
const person = "https://github.com/m-negahi";
const repository = `https://github.com/spirket/${name}`;

// A browser keeps style.css and site.js for a while. Their address changes with them, so a new page never gets an old one.
const version = require("crypto")
  .createHash("sha1")
  .update(["style.css", "site.js"].map((file) => fs.readFileSync(path.join(docs, file))).join(""))
  .digest("hex")
  .slice(0, 8);

// The pages, in the order of the "##" headings of both guides, without "Contents" and "License".
const order = ["install", "pay", "gateways", "several", "checkout", "payer", "bnpl", "refunds", "inquiries", "payouts", "statuses", "errors", "lost", "logs", "events", "stored", "tests", "custom", "settings", "live", "migrate", "upgrade"];
// The parts of a page that "On this page" lists, in the order of its "###" headings.
const parts = {
  pay: ["column", "start", "callback", "routes", "spa", "payment", "database"],
  gateways: ["features", "conditions", "banks", "facilitators", "credit", "sources"],
  several: ["accounts"],
  payer: ["enforced", "matched"],
  bnpl: ["order", "needs", "after"],
  refunds: ["refund", "other"],
  inquiries: ["setup", "ask", "services", "nothing"],
  payouts: ["setup", "send", "status", "lost"],
  errors: ["codes"],
  stored: ["publish", "history", "open", "prune"],
  tests: ["use", "failures"],
  custom: ["write", "setup", "more"],
  migrate: ["settings", "start", "verify", "open"],
  upgrade: ["to-nine-two", "to-nine", "to-four"],
};
const guides = { en: "README.md", fa: "README.fa.md" };
// The gateways of the first page and of the tables: the name in the settings, in English, and in Persian.
const providers = [["saman", "Saman", "سامان"], ["zarinpal", "Zarinpal", "زرین‌پال"], ["zibal", "Zibal", "زیبال"], ["jibit", "Jibit", "جیبیت"], ["vandar", "Vandar", "وندار"], ["payping", "PayPing", "پی‌پینگ"], ["nextpay", "NextPay", "نکست‌پی"], ["aqayepardakht", "Aqaye Pardakht", "آقای پرداخت"], ["novinopay", "NovinoPay", "نوینو"], ["sepal", "Sepal", "سپال"], ["paystar", "PayStar", "پی‌استار"], ["mellat", "Mellat", "به‌پرداخت ملت"], ["parsian", "Parsian", "پارسیان"], ["sadad", "Sadad", "سداد ملی"], ["pasargad", "Pasargad", "پاسارگاد"], ["irankish", "IranKish", "ایران‌کیش"], ["asanpardakht", "AsanPardakht", "آسان‌پرداخت"], ["sepehr", "Sepehr", "سپهر"], ["bitpay", "BitPay", "بیت‌پی"], ["shepa", "Shepa", "شپا"], ["parspal", "ParsPal", "پارس‌پال"], ["irandargah", "IranDargah", "ایران درگاه"], ["payfa", "Payfa", "پی‌فا"], ["sepordeh", "Sepordeh", "سپرده"], ["digipay", "Digipay", "دیجی‌پی"], ["torobpay", "TorobPay", "ترب‌پی"], ["snapppay", "SnappPay", "اسنپ‌پی"], ["azki", "Azki Vam", "ازکی‌وام"], ["tara", "Tara", "تارا"], ["bajet", "Bajet", "باجت"], ["vibe", "Vibe", "وایب"], ["etebarino", "Etebarino", "اعتبارینو"]];
// The credit services among them.
const credit = ["digipay", "torobpay", "snapppay", "azki", "tara", "bajet", "vibe", "etebarino"];

// logo is a gateway's logo, or the first letter of its name while the site has no logo of it.
function logo(name, label, from, size) {
  return fs.existsSync(path.join(docs, "images", "providers", `${name}.webp`))
    ? `<img src="${from}images/providers/${name}.webp" alt="" width="${size}" height="${size}" loading="lazy">`
    : `<span class="letter" aria-hidden="true">${escape([...label][0])}</span>`;
}
const commands = { go: "go get github.com/spirket/laravel-pardakht", rust: "cargo add laravel-pardakht", php: "composer require spirket/laravel-pardakht" };

const languages = {
  en: {
    dir: "ltr",
    url: site,
    other: { lang: "fa", label: "فارسی" },
    title: "Laravel Pardakht — Iranian payment gateways and BNPL",
    description:
      "Connect Laravel to 24 Iranian payment gateways and 8 buy now, pay later services. Follow the checkout and payment verification flow in PHP, Go or Rust.",
    titles: {
      install: "Install Laravel Pardakht in PHP, Go, or Rust",
      pay: "Take a payment in Laravel through an Iranian gateway",
      gateways: "Iranian payment gateways for Laravel: Saman, Zarinpal, Zibal, and 29 more",
      several: "Use multiple payment gateways in Laravel",
      checkout: "Build a checkout page with a choice of gateways",
      payer: "Check who paid: national code, mobile number, and allowed cards",
      bnpl: "Buy now, pay later with Digipay, TorobPay, SnappPay, and 5 more",
      refunds: "Refund, reverse, and settle a payment",
      inquiries: "Card, IBAN, and Shahkar inquiries with Vandar, Jibit, and NextPay",
      payouts: "Payouts to an IBAN with Vandar, Jibit, NextPay, and Aqaye Pardakht",
      statuses: "Payment statuses",
      errors: "Handle payment errors in Laravel",
      lost: "Handle a lost answer from a gateway",
      logs: "Payment logs",
      events: "Events for payments and refunds",
      stored: "Store payments in the database",
      tests: "Test payments with a fake gateway",
      custom: "Add a custom payment gateway",
      settings: "Configure Laravel Pardakht",
      live: "Prepare a gateway for production",
      migrate: "Migrate from shetabit/payment (multipay) to Laravel Pardakht",
      upgrade: "Upgrade Laravel Pardakht",
    },
    summaries: {
      install: "Add the package to an application in Laravel for PHP, Laravel Go, or Laravel Rust, and register its gateways.",
      pay: "Start a payment, send the customer to the gateway, and verify the payment when they come back.",
      gateways: "The 32 supported gateways, what each one can do, its limits, and the variables that it needs.",
      several: "Use several gateways, or several accounts at one gateway, from .env or from your own database.",
      checkout: "Show the customer the gateways that can take the amount of the order.",
      payer: "Find out whether the money came from the customer's own card, at the gateways that can check it.",
      bnpl: "Take payments in installments through a credit service, with the items and the customer of the order.",
      refunds: "Return money, reverse a payment, settle it, and tell a credit service about a delivery or a return.",
      inquiries: "Find out who owns a card, an IBAN, or a national code, and whether two of them belong to one person.",
      payouts: "Send money to an IBAN once, follow it, and handle a lost answer safely.",
      statuses: "The nine statuses of a payment, and what to do for each one.",
      errors: "The type of every error, the 33 codes of the package, and the gateway's own code beside them.",
      lost: "Verify a payment again from a job when the gateway's answer didn't arrive.",
      logs: "Every request, answer, and callback in the log, without keys, tokens, or whole card numbers.",
      events: "Listen for payments that were started, paid, or refunded, and for failures.",
      stored: "Keep payments and their events in two tables, for support and reports.",
      tests: "Take payments without a bank during development, and make them fail in a test.",
      custom: "Add a gateway that the package doesn't have, with the same locks, logs, events, and statuses.",
      settings: "Look up Laravel Pardakht environment variables and defaults for payment gateways, callbacks and stored transactions.",
      live: "What to check before real customers pay through a new gateway.",
      migrate: "Move a Laravel application from shetabit/payment or shetabit/multipay: the settings of each gateway, the start, the verification, and open payments.",
      upgrade: "Check the migrations and changes to refunds and payouts required when upgrading Laravel Pardakht.",
    },
    groups: {
      "Get started": ["install", "pay", "gateways"],
      Payments: ["several", "checkout", "payer", "bnpl", "refunds"],
      "Other services": ["inquiries", "payouts"],
      "When it goes wrong": ["statuses", "errors", "lost", "logs"],
      Reference: ["events", "stored", "tests", "custom", "settings", "live", "migrate", "upgrade"],
    },
    headline: "Iranian payment gateways for Laravel in PHP, Go, and Rust",
    lead: "32 gateways and credit services with one kind of payment, one set of errors, and clear rules for answers that never arrive.",
    yes: "Yes",
    no: "No",
    maybe: "Not known",
    only: "Show only gateways with",
    shown: "{n} of {all} gateways",
    start: "Start with the install",
    choose: "Choose your language. Every example follows it.",
    sim: {
      title: "See what verify answers",
      message: "The customer paid 250,000 tomans and comes back from the bank.",
      ask: "What happens at the callback?",
      answers: { paid: "Paid", canceled: "Canceled", twice: "Opened twice", other: "Another payment's callback", lost: "No answer" },
      status: { paid: "paid", canceled: "canceled", twice: "paid", other: "callback_mismatch", lost: "unknown" },
      says: {
        paid: "The money is yours.",
        canceled: "The customer left the bank's page.",
        twice: "The payment has already_verified, so you know that an earlier call verified it.",
        other: "The callback doesn't match this payment, so it is refused.",
        lost: "The money may have moved, so the payment isn't failed.",
      },
      result: {
        paid: "Deliver the order",
        canceled: "Offer another try",
        twice: "Deliver only if your order changed from unpaid to paid just now",
        other: "Nothing to deliver",
        lost: "Tell the customer that you are checking, and verify again from a job",
      },
      note: "This box shows the rules. It pays nothing.",
      more: "All the statuses",
    },
    add: "Add it to your app",
    addLead: "One command, and the gateway's key in .env. The fake gateway pays without a bank while you develop.",
    second: "Take a payment",
    with: { title: "32 gateways, one kind of payment", lead: "24 payment gateways, and 8 services for buy now, pay later.", more: "Settings and features of each gateway", note: "The names and logos belong to their owners. The package works with their public APIs and isn't made with them.", credit: "Buy now, pay later" },
    does: "Features",
    features: [
      ["pay", "One kind of payment", "Every gateway takes the same order and returns the same payment."],
      ["errors", "One set of errors", "About 650 codes of the gateways become 33 codes and 9 statuses."],
      ["several", "Several gateways at once", "And several accounts of one gateway, with a priority and a limit for each."],
      ["payer", "Payer checks", "Verify tells whether the money came from the payer's own card, where the gateway can check it."],
      ["bnpl", "Buy now, pay later", "The 8 credit services are gateways like the others."],
      ["lost", "Lost answers", "A payment that may have moved money is unknown, never failed."],
      ["refunds", "Refunds and reversals", "Where the gateway has them, in one way."],
      ["logs", "Complete logs", "Every request, without keys, tokens, or whole card numbers."],
      ["custom", "Custom gateways", "They get the locks, logs, events, and statuses of the package."],
    ],
    honest: "Start each new gateway with a small payment, and look at it in the gateway's panel.",
    honestMore: "Going to production",
    index: "The guide",
    guide: "Guide",
    source: "GitHub",
    menuOfPackages: "Packages",
    packages: "All packages",
    family: "A Spirket package",
    brand: "Spirket",
    spirket: "https://spirket.github.io/",
    made: "Made by",
    author: "Morteza Negahi",
    skip: "Skip to content",
    search: "Search",
    searchFor: "Search the guide",
    nothing: "Nothing found.",
    language: "Code in",
    theme: "Switch between light and dark",
    menu: "Menu",
    copy: "Copy",
    copied: "Copied",
    markdown: "Copy as Markdown",
    onPage: "On this page",
    edit: "Edit this page",
    problem: "Report a problem",
    changes: "Changelog",
    note: "Note",
    warning: "Warning",
    previousPage: "Previous",
    nextPage: "Next",
  },
  fa: {
    dir: "rtl",
    url: `${site}fa/`,
    other: { lang: "en", label: "English" },
    title: "اتصال درگاه پرداخت و خرید اقساطی به لاراول | Laravel Pardakht",
    description:
      "با یک API به ۲۴ درگاه پرداخت ایرانی و ۸ سرویس خرید اقساطی وصل شوید. مراحل ثبت سفارش، بازگشت از درگاه و تأیید تراکنش را با مثال‌های PHP، Go و Rust ببینید.",
    titles: {
      install: "نصب Laravel Pardakht در PHP، Go یا Rust",
      pay: "دریافت پرداخت در لاراول با درگاه ایرانی",
      gateways: "درگاه‌های پرداخت ایرانی برای لاراول: سامان، زرین‌پال، زیبال و ۲۹ درگاه دیگر",
      several: "استفاده از چند درگاه پرداخت در لاراول",
      checkout: "صفحه‌ی انتخاب درگاه برای مشتری",
      payer: "بررسی پرداخت‌کننده: کد ملی، موبایل و کارت‌های مجاز",
      bnpl: "خرید اقساطی با دیجی‌پی، ترب‌پی، اسنپ‌پی و ۵ سرویس دیگر",
      refunds: "استرداد، لغو و تسویه‌ی پرداخت",
      inquiries: "استعلام کارت، شبا و شاهکار با وندار، جیبیت و نکست‌پی",
      payouts: "واریز به شبا با وندار، جیبیت، نکست‌پی و آقای پرداخت",
      statuses: "وضعیت‌های پرداخت",
      errors: "مدیریت خطاهای پرداخت در لاراول",
      lost: "وقتی پاسخ درگاه نمی‌رسد",
      logs: "لاگ پرداخت‌ها",
      events: "ایونت‌های پرداخت و استرداد",
      stored: "ذخیره‌ی پرداخت‌ها در دیتابیس",
      tests: "تست پرداخت با درگاه fake",
      custom: "افزودن درگاه پرداخت دلخواه",
      settings: "تنظیمات Laravel Pardakht",
      live: "آماده‌سازی درگاه برای محیط واقعی",
      migrate: "مهاجرت از shetabit/payment (multipay) به Laravel Pardakht",
      upgrade: "به‌روزرسانی Laravel Pardakht",
    },
    summaries: {
      install: "پکیج را به برنامه‌ای در Laravel برای PHP، Laravel Go یا Laravel Rust اضافه کنید و درگاه‌های آن را ثبت کنید.",
      pay: "پرداخت را شروع کنید، مشتری را به درگاه بفرستید و پس از بازگشت او پرداخت را تایید کنید.",
      gateways: "۳۲ درگاه پشتیبانی‌شده، امکانات و محدودیت‌های هر کدام و متغیرهایی که لازم دارد.",
      several: "چند درگاه یا چند حساب از یک درگاه، از ‎.env‎ یا از دیتابیس خودتان.",
      checkout: "درگاه‌هایی را که مبلغ سفارش را می‌پذیرند به مشتری نشان دهید.",
      payer: "بدانید پول از کارت خود مشتری آمده است یا نه، در درگاه‌هایی که می‌توانند آن را بررسی کنند.",
      bnpl: "با کالاها و مشخصات مشتری، پرداخت قسطی را از طریق یک سرویس اعتباری دریافت کنید.",
      refunds: "پول را برگردانید، پرداخت را لغو یا تسویه کنید و تحویل یا مرجوعی را به سرویس اعتباری اعلام کنید.",
      inquiries: "صاحب یک کارت، شبا یا کد ملی را مشخص کنید و ببینید دو مشخصه متعلق به یک نفر است یا نه.",
      payouts: "پول را فقط یک بار به شبا بفرستید، آن را پیگیری کنید و نرسیدن پاسخ را بدون خطر مدیریت کنید.",
      statuses: "نُه وضعیت پرداخت و اقدام شما در هر کدام.",
      errors: "نوع خطاها، ۳۳ کد پکیج و کد خود درگاه در کنار آن‌ها.",
      lost: "وقتی پاسخ درگاه نمی‌رسد، پرداخت را از یک job دوباره تایید کنید.",
      logs: "همه‌ی درخواست‌ها، پاسخ‌ها و callbackها در لاگ، بدون کلید، توکن یا شماره‌ی کامل کارت.",
      events: "به پرداخت‌های شروع‌شده، انجام‌شده و مستردشده و به خطاها گوش دهید.",
      stored: "پرداخت‌ها و ایونت‌های آن‌ها را برای پشتیبانی و گزارش در دو جدول نگه دارید.",
      tests: "هنگام توسعه بدون بانک پرداخت بگیرید و در تست، پرداخت را ناموفق کنید.",
      custom: "درگاهی را که در پکیج نیست اضافه کنید، با همان قفل، لاگ، ایونت و وضعیت‌ها.",
      settings: "متغیرهای محیطی و مقادیر پیش‌فرض Laravel Pardakht برای درگاه‌های پرداخت، بازگشت از درگاه و ذخیرهٔ تراکنش‌ها را ببینید.",
      live: "مواردی که پیش از پرداخت مشتریان واقعی با یک درگاه جدید بررسی می‌کنید.",
      migrate: "برنامه‌ی لاراولی خود را از shetabit/payment یا shetabit/multipay منتقل کنید: تنظیمات هر درگاه، شروع و تایید پرداخت و پرداخت‌های باز.",
      upgrade: "برای ارتقای Laravel Pardakht تغییرات مایگریشن‌ها، بازپرداخت و تسویه را به تفکیک نسخه ببینید.",
    },
    groups: {
      شروع: ["install", "pay", "gateways"],
      پرداخت‌ها: ["several", "checkout", "payer", "bnpl", "refunds"],
      "سرویس‌های دیگر": ["inquiries", "payouts"],
      "وقتی مشکلی پیش می‌آید": ["statuses", "errors", "lost", "logs"],
      مرجع: ["events", "stored", "tests", "custom", "settings", "live", "migrate", "upgrade"],
    },
    headline: "درگاه پرداخت برای لاراول در PHP، Go و Rust",
    lead: "۳۲ درگاه و سرویس اعتباری با یک نوع پرداخت، یک مجموعه خطا و قانون مشخص برای پاسخ‌هایی که نمی‌رسند.",
    yes: "دارد",
    no: "ندارد",
    maybe: "نامشخص",
    only: "فقط درگاه‌هایی که این را دارند",
    shown: "{n} درگاه از {all}",
    start: "شروع با نصب",
    choose: "زبان خود را انتخاب کنید. همه‌ی مثال‌ها با همان زبان نشان داده می‌شوند.",
    sim: {
      title: "پاسخ تایید را ببینید",
      message: "مشتری ۲۵۰٬۰۰۰ تومان پرداخت کرده و از بانک برمی‌گردد.",
      ask: "در callback چه اتفاقی می‌افتد؟",
      answers: { paid: "پرداخت شد", canceled: "منصرف شد", twice: "دو بار باز شد", other: "callback یک پرداخت دیگر", lost: "پاسخی نیامد" },
      status: { paid: "paid", canceled: "canceled", twice: "paid", other: "callback_mismatch", lost: "unknown" },
      says: {
        paid: "پول قطعی است.",
        canceled: "مشتری صفحه‌ی بانک را ترک کرد.",
        twice: "پرداخت already_verified دارد، یعنی قبلاً یک بار تایید شده است.",
        other: "این callback با پرداخت مطابقت ندارد و رد می‌شود.",
        lost: "ممکن است پول جابه‌جا شده باشد، پس پرداخت failed نیست.",
      },
      result: {
        paid: "سفارش را تحویل دهید",
        canceled: "پیشنهاد تلاش دوباره بدهید",
        twice: "فقط اگر سفارش همین حالا از پرداخت‌نشده به پرداخت‌شده تغییر کرد تحویل دهید",
        other: "چیزی برای تحویل نیست",
        lost: "به مشتری بگویید پرداخت در حال بررسی است و از یک job دوباره تایید کنید",
      },
      note: "این کادر فقط رفتار پکیج را نشان می‌دهد و پرداختی انجام نمی‌دهد.",
      more: "همه‌ی وضعیت‌ها",
    },
    add: "به برنامه‌تان اضافه کنید",
    addLead: "یک دستور، و کلید درگاه در ‎.env‎. هنگام توسعه، درگاه fake پرداخت را بدون بانک انجام می‌دهد.",
    second: "دریافت پرداخت",
    with: { title: "۳۲ درگاه، یک نوع پرداخت", lead: "۲۴ درگاه پرداخت و ۸ سرویس خرید اقساطی.", more: "تنظیمات و امکانات هر درگاه", note: "نام‌ها و نشان‌ها متعلق به صاحبانشان است. پکیج با API عمومی آن‌ها کار می‌کند و با همکاری آن‌ها ساخته نشده است.", credit: "خرید اقساطی" },
    does: "امکانات پکیج",
    features: [
      ["pay", "یک نوع پرداخت", "همه‌ی درگاه‌ها یک نوع سفارش می‌گیرند و یک نوع پرداخت برمی‌گردانند."],
      ["errors", "یک مجموعه خطا", "حدود ۶۵۰ کد درگاه‌ها به ۳۳ کد و ۹ وضعیت تبدیل می‌شوند."],
      ["several", "چند درگاه هم‌زمان", "و چند حساب از یک درگاه، هر کدام با اولویت و سقف خودش."],
      ["payer", "بررسی پرداخت‌کننده", "پس از تایید می‌دانید پول از کارت خود پرداخت‌کننده آمده است یا نه، در درگاه‌هایی که این امکان را دارند."],
      ["bnpl", "خرید اقساطی", "۸ سرویس اعتباری مانند هر درگاه دیگری کار می‌کنند."],
      ["lost", "مدیریت پاسخ نرسیده", "پرداختی که ممکن است پول آن جابه‌جا شده باشد unknown است، نه failed."],
      ["refunds", "استرداد و لغو", "با یک روش، در هر درگاهی که آن را دارد."],
      ["logs", "لاگ کامل", "همه‌ی درخواست‌ها، بدون کلید، توکن و شماره‌ی کامل کارت."],
      ["custom", "درگاه دلخواه", "با همان قفل، لاگ، ایونت و وضعیت‌های پکیج کار می‌کند."],
    ],
    honest: "هر درگاه جدید را با یک پرداخت کوچک شروع کنید و آن را در پنل درگاه ببینید.",
    honestMore: "آماده‌سازی برای محیط واقعی",
    index: "راهنما",
    guide: "راهنما",
    source: "گیت‌هاب",
    menuOfPackages: "پکیج‌ها",
    packages: "همه‌ی پکیج‌ها",
    family: "از پکیج‌های اسپرکت",
    brand: "اسپرکت",
    spirket: "https://spirket.github.io/fa/",
    made: "ساخته‌ی",
    author: "مرتضی نگهی",
    skip: "رفتن به محتوا",
    search: "جست‌وجو",
    searchFor: "جست‌وجو در راهنما",
    nothing: "چیزی پیدا نشد.",
    language: "زبان کد",
    theme: "تغییر حالت روشن و تیره",
    menu: "فهرست",
    copy: "کپی",
    copied: "کپی شد",
    markdown: "کپی به‌صورت Markdown",
    onPage: "در این صفحه",
    edit: "ویرایش این صفحه",
    problem: "گزارش مشکل",
    changes: "تغییرات نسخه‌ها",
    note: "نکته",
    warning: "هشدار",
    previousPage: "قبلی",
    nextPage: "بعدی",
  },
};

// The languages of the code, in the order of every menu. A new visitor sees the first one.
const codes = { rust: "Rust", go: "Go", php: "PHP" };
const firstCode = Object.keys(codes)[0];

const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

// Persian text reads from right to left inside code that doesn't, so each piece of it keeps to itself.
const highlight = (source, language) =>
  hljs
    .highlight(source, { language: { sh: "bash" }[language] ?? language })
    .value.replace(/(\/\/ )([^<\n]*[\u0600-\u06ff][^<\n]*)/g, '$1<bdi dir="rtl">$2</bdi>')
    .replace(/(<span class="hljs-string">)([^<]*[\u0600-\u06ff][^<]*)(<\/span>)/g, "$1<bdi>$2</bdi>$3");

const icon = (shape, kind = "") => `<svg class="icon ${kind}" viewBox="0 0 20 20" aria-hidden="true"><path d="${shape}"/></svg>`;
const icons = {
  search: icon("M9 15A6 6 0 1 0 9 3a6 6 0 0 0 0 12Zm4.5-1.5L17 17"),
  theme: icon("M10 17a7 7 0 1 0 0-14v14Zm0 0a7 7 0 0 1 0-14"),
  menu: icon("M3 6h14M3 10h14M3 14h14"),
  copy: icon("M7 7V3h10v10h-4M3 7h10v10H3z"),
  forward: icon("M4 10h12m-5-5 5 5-5 5", "arrow"),
  back: icon("m12 5-5 5 5 5", "arrow"),
};
// The mark of Spirket, and the flags beside the name of the other language, as on spirket.github.io.
const mark = `<svg class="mark" viewBox="0 0 32 32" aria-hidden="true"><path d="M5 3v10c0 8 3 13 8 15M27 3v10c0 8-3 13-8 15"/><path class="day" d="M13.75 7h4.5v13h-4.5z"/></svg>`;
const flags = {
  fa: `<svg class="flag" viewBox="0 0 24 16" aria-hidden="true"><path fill="#239f40" d="M0 0h24v5.4H0z"/><path fill="#fff" d="M0 5.4h24v5.2H0z"/><path fill="#da0000" d="M0 10.6h24V16H0z"/><circle cx="12" cy="8" r="1.5" fill="#da0000"/></svg>`,
  en: `<svg class="flag" viewBox="0 0 24 16" aria-hidden="true"><path fill="#012169" d="M0 0h24v16H0z"/><path stroke="#fff" stroke-width="3.2" d="m0 0 24 16M24 0 0 16"/><path stroke="#c8102e" stroke-width="1.3" d="m0 0 24 16M24 0 0 16"/><path stroke="#fff" stroke-width="5.4" d="M12 0v16M0 8h24"/><path stroke="#c8102e" stroke-width="3.2" d="M12 0v16M0 8h24"/></svg>`,
};

const copyButton = (text) => `<button type="button" class="copy" aria-label="${text.copy}" title="${text.copy}">${icons.copy}</button>`;

function languageSwitch(text, label = "") {
  return `<div class="switch" role="group" aria-label="${text.language}" dir="ltr">${Object.entries(codes)
    .map(([id, title]) => `<button type="button" data-code="${id}">${label}${title}</button>`)
    .join("")}</div>`;
}

// blocks reads the code of a guide: { go, rust, php } for a block in the three languages, or { only, language } for one.
function blocks(source) {
  const found = [];
  const body = source.replace(/(?:```[a-z]+(?: (?:go|rust|php))?\n[^]*?\n```\n*)+/g, (group) => {
    const parts = [...group.matchAll(/```([a-z]+)(?: (go|rust|php))?\n([^]*?)\n```/g)].map(([, language, tab, code]) => ({
      language,
      tab: tab ?? (language in codes ? language : undefined),
      code,
    }));
    // Two of the three languages are tabs too: the third one has nothing to add at that step.
    const tabs = parts.length > 1 && parts.every((part) => part.tab) && new Set(parts.map((part) => part.tab)).size > 1;
    // A language can have more than one file at a step. Its first file goes with the first file of the others,
    // its second with their second, so that the reader sees only the files of the chosen language.
    const rows = [];
    if (tabs) {
      const seen = {};
      for (const part of parts) {
        const at = (seen[part.tab] = (seen[part.tab] ?? -1) + 1);
        (rows[at] ??= Object.assign([], { tabs: true })).push(part);
      }
    }
    return (tabs ? rows : parts.map((part) => [part]))
      .map((members) => {
        found.push(members);
        return `{{code ${found.length - 1}}}\n\n`;
      })
      .join("");
  });

  return { body, found };
}

// A block that starts with its file's name as a comment, such as "// bootstrap/app.go", shows the name above the code.
function named(code) {
  const [, file, rest] = code.match(/^(?:\/\/|#) ((?:[\w.-]+\/)*[\w.-]*\.(?:go|rs|php|env|toml|json))\n([^]*)$/) ?? [];
  return file ? [` data-file="${file}"`, rest] : ["", code];
}

// head is the bar above a block of code, with a tab for each language that the block has.
const head = (ids, text) =>
  `<div class="head" role="group" aria-label="${text.language}">${ids.map((id) => `<button type="button" data-code="${id}">${codes[id]}</button>`).join("")}</div>`;

function figure(members, text) {
  if (members.length === 1 && !members.tabs) {
    const [{ language, code }] = members;
    const [file, rest] = named(code);
    return `<figure class="code prompt" dir="ltr"><pre tabindex="0"${file}><code>${highlight(rest, language)}</code></pre>${copyButton(text)}</figure>`;
  }
  const panels = Object.keys(codes).filter((id) => members.some((member) => member.tab === id)).map((id) => {
    const { language, code } = members.find((member) => member.tab === id);
    const [file, rest] = named(code);
    return `<pre class="${id}" tabindex="0"${file}><code>${highlight(rest, language)}</code></pre>`;
  });

  return `<figure class="code" dir="ltr">${head(Object.keys(codes).filter((id) => members.some((member) => member.tab === id)), text)}${panels.join("")}${copyButton(text)}</figure>`;
}

// anchor is the name that GitHub gives a heading, which the links of the English guide use.
const anchor = (title) => title.toLowerCase().replace(/[^a-z0-9 -]/g, "").replace(/ /g, "-");

// pagesOf splits a guide at its "##" headings. The Persian guide names each heading in the line before it.
function pagesOf(id) {
  const text = languages[id];
  const source = fs
    .readFileSync(path.join(repo, guides[id]), "utf8")
    .replace(/^<\/?div[^>]*>\n/gm, "")
    .replace(/^<a name="([^"]+)"><\/a>\n\n(#+ .*)$/gm, "$2 {#$1}");
  const found = source
    .split(/^(?=## )/m)
    .slice(2, -1)
    .map((part) => {
      const [, title, name = anchor(title), body] = part.match(/^## (.*?)(?: \{#([^}]+)\})?\n([^]*)$/);
      return { title, name, body };
    });
  if (found.length !== order.length) throw new Error(`${guides[id]} has ${found.length} pages, and the site has ${order.length}`);
  // A link to a heading of the guide becomes a link to its page.
  const pageOf = Object.fromEntries(found.map(({ name }, at) => [name, order[at]]));
  // A link to a "###" heading goes to that heading on its page.
  const partOf = Object.fromEntries(
    found.flatMap(({ body }, at) =>
      [...body.matchAll(/^### (.*?)(?: \{#([^}]+)\})?$/gm)].map(([, heading, name = anchor(heading)], part) => [name, `../${order[at]}/#${(parts[order[at]] ?? [])[part]}`]),
    ),
  );
  const pages = found.map(({ title, body }, at) => {
    const names = [...(parts[order[at]] ?? [])];
    return {
      id: order[at],
      title,
      summary: text.summaries[order[at]],
      body: body
        .replace(/\]\(#([^)]+)\)/g, (_, name) => {
          if (partOf[name]) return `](${partOf[name]})`;
          if (!pageOf[name]) throw new Error(`${guides[id]} links to #${name}, which is no page`);
          return `](../${pageOf[name]}/)`;
        })
        .replace(/^### (.*?)(?: \{#[^}]+\})?$/gm, (_, heading) => {
          if (!names.length) throw new Error(`"${heading}" in ${guides[id]} needs a name in parts`);
          return `### ${heading} {#${names.shift()}}`;
        }),
    };
  });

  return Object.entries(text.groups).flatMap(([group, members]) => members.map((member) => ({ group, ...pages.find((page) => page.id === member) })));
}

// who is a gateway as a reader knows it: its logo, its name in the page's language, and the name that goes in .env.
function who(id, text) {
  const [, en, fa] = providers.find(([name]) => name === id) ?? [];
  return en && `<span class="who">${logo(id, text.dir === "rtl" ? fa : en, text.dir === "rtl" ? "../../" : "../", 32)}<span><strong>${text.dir === "rtl" ? fa : en}</strong><code dir="ltr">${id}</code></span></span>`;
}

// withNames puts that in the first cell of each row of a plain table that begins with a gateway's name.
function withNames(table, text) {
  // Each cell knows the name of its column, which a phone shows where the head of the table doesn't fit.
  const labels = [...table.matchAll(/<th[^>]*>([^]*?)<\/th>/g)].map(([, label]) => label.replace(/<[^>]+>/g, ""));
  const labelled = table.replace(/<tr>\s*((?:<td[^>]*>[^]*?<\/td>\s*)+)<\/tr>/g, (_, row) => {
    let at = 0;
    return `<tr>${row.replace(/<td([^>]*)>/g, (_, rest) => `<td${rest} data-label="${escape(labels[at++] ?? "")}">`)}</tr>`;
  });
  // A cell that has only gateways' names shows each of them with its logo.
  const listed = labelled.replace(/<td([^>]*)>((?:<code>[a-z]+<\/code>(?:[,،] )?){2,})<\/td>/g, (cell, rest, codes) => {
    const ids = [...codes.matchAll(/<code>([a-z]+)</g)].map(([, id]) => id);
    return ids.every((id) => who(id, text)) ? `<td${rest}><div class="group">${ids.map((id) => who(id, text)).join("")}</div></td>` : cell;
  });
  return listed.replace(/<tr>(\s*)<td([^>]*)><code>([a-z]+)<\/code><\/td>/g, (row, space, rest, id) => (who(id, text) ? `<tr>${space}<th scope="row"${rest}>${who(id, text)}</th>` : row));
}

// ticks makes a table of providers and what each can do easy to scan: a logo and a name for each provider,
// a mark in place of "✓" and "—", and the column's name in each cell, which a phone shows in place of the head.
function ticks(table, text, theirs) {
  const labels = [...table.matchAll(/<th[^>]*>([^]*?)<\/th>/g)].map(([, label]) => label.replace(/<[^>]+>/g, ""));
  const body = table.replace(/<tr>\s*((?:<td[^>]*>[^]*?<\/td>\s*)+)<\/tr>/g, (_, row) => {
    const cells = [...row.matchAll(/<td[^>]*>([^]*?)<\/td>/g)].map(([, cell]) => cell.trim());
    // A row with only its first cell is the heading of the group of rows under it.
    if (cells.length > 1 && cells.slice(1).every((cell) => !cell)) {
      const name = cells[0].replace(/<[^>]+>/g, "").replace(/\s*\((BNPL)\)/, ' <span class="badge">$1</span>');
      return `<tr class="group"><th scope="colgroup" colspan="${cells.length}">${name}</th></tr>`;
    }
    const [, id] = cells[0].match(/^<code>([a-z]+)<\/code>$/) ?? [];
    const head = who(id, text)
      ? `<th scope="row">${who(id, text)}</th>`
      : `<th scope="row">${cells[0]}</th>`;
    const rest = cells.slice(1).map((cell, at) => {
      const label = ` data-label="${escape(labels[at + 1])}"`;
      const more = cell.replace(/^[✓—]\s*/, "");
      if (cell.startsWith("✓")) return `<td class="yes"${label}><span class="tick"><svg class="icon" viewBox="0 0 20 20" aria-hidden="true"><path d="m4 10.5 4 4 8-9"/></svg><span class="unseen">${text.yes}</span></span>${more ? `<span class="more">${more}</span>` : ""}</td>`;
      if (cell.startsWith("—") || !cell) return `<td class="no"${label}><span class="tick"><svg class="icon" viewBox="0 0 20 20" aria-hidden="true"><path d="m5.5 5.5 9 9m0-9-9 9"/></svg></span><span class="unseen">${text.no}</span></td>`;
      // A question mark is for a gateway whose full documentation we didn't find: it may have this.
      if (cell.startsWith("?")) return `<td class="maybe"${label}><span class="tick" aria-hidden="true">?</span><span class="unseen">${text.maybe}</span></td>`;
      return `<td class="some"${label}><span class="more">${cell}</span></td>`;
    });
    return `<tr>${head}${rest.join("")}</tr>`;
  });

  return `<div class="ticks${theirs ? " theirs" : ""}" data-only="${escape(text.only)}" data-shown="${escape(text.shown)}"><div class="table" tabindex="0">${body}</div></div>`;
}

function article(page, text) {
  const contents = [];
  const { body: source, found } = blocks(page.body);
  // The first table of marks on a page is what the package does. A later one is what only the provider has, and is drawn more quietly.
  let tables = 0;
  let body = marked
    .parse(source)
    // "> [!NOTE]" and "> [!WARNING]", as GitHub writes them.
    .replace(/<blockquote>\s*<p>\[!(NOTE|WARNING|CAUTION)\]\s*([^]*?)<\/blockquote>/g, (_, mark, rest) => {
      const kind = mark === "NOTE" ? "note" : "warning";
      return `<div class="callout ${kind}" role="note"><strong>${text[kind]}</strong><p>${rest}</div>`;
    })
    .replace(/<h3>(.*?) \{#([a-z-]+)\}<\/h3>/g, (_, title, anchor) => {
      contents.push({ title, anchor });
      return `<h2 id="${anchor}"><a href="#${anchor}">${title}</a></h2>`;
    })
    .replace(/<p>\{\{code (\d+)\}\}<\/p>/g, (_, at) => figure(found[at], text))
    .replace(/<table>[^]*?<\/table>/g, (table) => (table.includes("✓") ? ticks(table, text, tables++ > 0) : `<div class="table names" tabindex="0">${withNames(table, text)}</div>`))
    // A gateway's name in bold code, alone on its line and followed by its lines of .env, is a box with the gateway's logo
    // and name over the lines. Boxes that follow each other stand side by side.
    .replace(/<p><strong><code>([a-z-]+)<\/code><\/strong><\/p>\s*(<figure class="code prompt"[^]*?<\/figure>)/g, (all, id, lines) => (who(id, text) ? `<div class="env"><p>${who(id, text)}</p>${lines}</div>` : all))
    .replace(/(?:<div class="env">[^]*?<\/figure><\/div>\s*)+/g, (boxes) => `<div class="envs">${boxes}</div>\n`)
    // Where the text says what a mark of the table means, it shows the mark as the table draws it.
    .replace(/(^|[\s>])<strong>\?<\/strong>/gm, (_, before) => `${before}<span class="mark maybe" role="img" aria-label="${text.maybe}">?</span>`)
    .replace(/(^|[\s>])(?:<strong>([✓—])<\/strong>|([✓—])(?=\s(?:means|یعنی)))/gm, (_, before, bold, plain) => {
      const [name, label, path] = (bold ?? plain) === "✓" ? ["yes", text.yes, "m4 10.5 4 4 8-9"] : ["no", text.no, "m5.5 5.5 9 9m0-9-9 9"];
      return `${before}<span class="mark ${name}" role="img" aria-label="${label}"><svg class="icon" viewBox="0 0 20 20" aria-hidden="true"><path d="${path}"/></svg></span>`;
    });
  if (/\{\{|\{#/.test(body)) throw new Error(`${page.id} has a mark that wasn't replaced`);

  return {
    contents,
    // A slug in Persian letters reads from right to left, and everything else in code from left to right.
    body: body.replace(/<code>([^<]*)/g, (_, code) => `<code dir="${/[\u0600-\u06ff]/.test(code) && !/[A-Za-z]/.test(code) ? "rtl" : "ltr"}">${code}`),
  };
}

// markdown is the page for a reader that isn't a browser.
const markdown = (page, text) =>
  `# ${text.titles[page.id]}\n\n${page.summary}\n${page.body.replace(/\]\(\.\.\/([a-z]+)\/\)/g, "](../$1/index.md)").replace(/^### (.*?) \{#[a-z-]+\}$/gm, "## $1").replace(/^```([a-z]+) (?:go|rust|php)$/gm, "```$1")}`;

// sections are what the search looks through: each part of a page, without its marks.
function sections(page, body) {
  return body
    .split(/(?=<h2 id=")/)
    .map((part) => {
      const heading = part.match(/^<h2 id="([a-z-]+)"><a[^>]*>(.*?)<\/a><\/h2>/);
      const plain = part
        .slice(heading?.[0].length ?? 0)
        .replace(/<\/(p|td|th|li|pre|h2)>|<\/code>(?=<code)/g, " ")
        .replace(/<[^>]+>/g, "")
        .replace(/&lt;/g, "<")
        .replace(/&gt;/g, ">")
        .replace(/&quot;/g, '"')
        .replace(/&#(?:39|x27);/g, "'")
        .replace(/&amp;/g, "&")
        .replace(/\s+/g, " ")
        .trim();
      return {
        page: page.title,
        title: heading?.[2].replace(/<[^>]+>/g, "") ?? "",
        url: `${page.id}/${heading ? `#${heading[1]}` : ""}`,
        text: heading ? plain : `${page.summary} ${plain}`,
      };
    })
    .filter(({ text }) => text);
}

// linked is what search engines read about a page: https://schema.org in JSON-LD.
function linked(id, at, title, description) {
  const text = languages[id];
  const author = { "@type": "Person", "@id": `${person}#person`, name: languages.en.author, alternateName: languages.fa.author, url: person };
  const source = {
    "@type": "SoftwareSourceCode",
    "@id": `${site}#package`,
    name,
    alternateName: ["Laravel Pardakht", "Laravel Iranian payment gateway", "درگاه پرداخت لاراول"],
    description: languages.en.description,
    url: site,
    codeRepository: repository,
    programmingLanguage: Object.values(codes),
    license: "https://opensource.org/license/mit",
    author,
  };
  const graph = at
    ? [
        { "@type": "TechArticle", headline: title, description, inLanguage: id, url: `${text.url}${at}`, author, about: { "@id": source["@id"] }, isPartOf: { "@id": `${text.url}#site` } },
        {
          "@type": "BreadcrumbList",
          itemListElement: [
            { "@type": "ListItem", position: 1, name, item: text.url },
            { "@type": "ListItem", position: 2, name: title, item: `${text.url}${at}` },
          ],
        },
      ]
    : [{ "@type": "WebSite", "@id": `${text.url}#site`, name, alternateName: text.title, url: text.url, inLanguage: id }, source];

  return JSON.stringify({ "@context": "https://schema.org", "@graph": graph }).replace(/</g, "\\u003c");
}

// footer has the author, and the ways into the project.
function footer(id) {
  const text = languages[id];

  return `<footer><a class="family" href="${text.spirket}">${text.family}</a><span>${text.made} <a href="${person}" rel="author">${text.author}</a></span><a href="${text.spirket}packages/">${text.packages}</a><a href="${repository}">${text.source}</a><a href="${repository}/blob/main/LICENSE">MIT</a></footer>`;
}

function layout(id, { at = "", title, headline = title, description, kind, main }) {
  const text = languages[id];
  const up = "../".repeat((id === "fa") + (at !== ""));
  const home = at ? "../" : "./";
  // The way to the other language is in the bar, and in the menu of a narrow screen.
  const other = `<a class="other" href="${up}${text.other.lang === "fa" ? "fa/" : ""}${at || (text.other.lang === "fa" ? "" : "./")}" lang="${text.other.lang}" hreflang="${text.other.lang}">${flags[text.other.lang]}${text.other.label}</a>`;

  return `<!doctype html>
<html lang="${id}" dir="${text.dir}" data-code="${firstCode}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${title}</title>
  <meta name="description" content="${escape(description)}">
  <meta name="author" content="${text.author}">
  <link rel="canonical" href="${text.url}${at}">
  <link rel="alternate" hreflang="en" href="${languages.en.url}${at}">
  <link rel="alternate" hreflang="fa" href="${languages.fa.url}${at}">
  <link rel="alternate" hreflang="x-default" href="${languages.en.url}${at}">
  <meta name="robots" content="max-image-preview:large">
  <meta property="og:type" content="${at ? "article" : "website"}">
  <meta property="og:site_name" content="${name}">
  <meta property="og:locale" content="${id === "fa" ? "fa_IR" : "en_US"}">
  <meta property="og:locale:alternate" content="${id === "fa" ? "en_US" : "fa_IR"}">
  <meta property="og:title" content="${escape(title)}">
  <meta property="og:description" content="${escape(description)}">
  <meta property="og:url" content="${text.url}${at}">
  <meta property="og:image" content="${site}images/social.jpg">
  <meta property="og:image:width" content="1280">
  <meta property="og:image:height" content="640">
  <meta property="og:image:alt" content="${escape(text.title)}">
  <meta name="twitter:card" content="summary_large_image">
  <link rel="alternate" type="text/markdown" href="${text.url}${at}index.md">
  <script type="application/ld+json">${linked(id, at, headline, description)}</script>
  <link rel="icon" href="${up}images/icon.svg" type="image/svg+xml">
  <link rel="preload" href="${up}fonts/${id === "fa" ? "vazirmatn-arabic" : "schibsted-grotesk"}.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="stylesheet" href="${up}style.css?v=${version}">
  <script src="https://spirket.github.io/assets/packages-menu.js" defer></script>
  <script>try { document.documentElement.dataset.theme = localStorage.getItem("theme") ?? ""; const code = new URLSearchParams(location.search).get("code") ?? localStorage.getItem("code"); document.documentElement.dataset.code = ${JSON.stringify(Object.keys(codes)).replace(/"/g, "'")}.includes(code) ? code : "${firstCode}"; } catch {}</script>
  <script src="${up}site.js?v=${version}" defer></script>
</head>
<body class="${kind}" data-home="${home}">
  <a class="skip" href="#content">${text.skip}</a>
  <header class="bar">
    <div class="inner">
      <div class="names"><a class="brand" href="${text.spirket}">${mark}<span>${text.brand}</span></a><i aria-hidden="true">/</i><a class="name" href="${home}" dir="ltr">${name}</a></div>
      <nav>
        <a href="${home}install/"${kind === "docs" ? ' aria-current="true"' : ""}>${text.guide}</a>
        <a href="${repository}">${text.source}</a>
        <spirket-packages lang="${id}" current="${name}"><a href="${text.spirket}packages/">${text.menuOfPackages}</a></spirket-packages>
      </nav>
      <div class="tools">
        <button type="button" class="search" aria-label="${text.search}">${icons.search}<span>${text.search}</span><kbd aria-hidden="true">/</kbd></button>
        <div class="code-in"><span>${text.language}</span>${languageSwitch(text)}</div>
        <button type="button" class="theme" aria-label="${text.theme}">${icons.theme}</button>
        ${other}
        ${kind === "docs" ? `<button type="button" class="menu" aria-expanded="false" aria-controls="menu" aria-label="${text.menu}">${icons.menu}</button>` : ""}
      </div>
    </div>
  </header>
${main.replace("<!--other-->", other)}
  <p class="unseen" role="status" data-copied="${text.copied}"></p>
  <dialog class="finder" aria-label="${text.searchFor}" data-nothing="${text.nothing}">
    <form method="dialog">${icons.search}<input type="search" placeholder="${text.searchFor}" aria-label="${text.searchFor}" autocomplete="off"><button aria-label="Esc">Esc</button></form>
    <ol></ol>
  </dialog>
</body>
</html>
`;
}

function homePage(id, pages) {
  const text = languages[id];
  const { sim } = text;
  const code = (page, at) => blocks(pages.find((one) => one.id === page).body).found[at];
  const guide = Object.keys(text.groups)
    .map((group) => {
      const items = pages.filter((page) => page.group === group).map((page) => `<li><a href="${page.id}/">${page.title}</a></li>`);
      return `<div><h3>${group}</h3><ul>${items.join("")}</ul></div>`;
    })
    .join("\n        ");
  const features = text.features
    .map(([page, title, line]) => `<li><a href="${page}/"><strong>${title}</strong><span>${line}</span></a></li>`)
    .join("\n        ");
  const install = Object.entries(commands)
    .map(([tab, command]) => `<code class="${tab}">${escape(command)}</code>`)
    .join("");
  // The box opens on the answer that needs the most care. site.js draws the others from data-words.
  const first = "lost";
  const answers = Object.entries(sim.answers)
    .map(([answer, label]) => `<button type="button" data-answer="${answer}" aria-pressed="${answer === first}">${label}</button>`)
    .join("");
  const words = escape(JSON.stringify({ status: sim.status, says: sim.says, result: sim.result }));

  return layout(id, {
    title: text.title,
    description: text.description,
    kind: "home",
    main: `  <main id="content">
    <section class="hero">
      <div class="promise">
        <h1>${text.headline}</h1>
        <p>${text.lead}</p>
        <a class="button" href="install/">${text.start}${icons.forward}</a>
      </div>
      <form class="demo sim" data-words="${words}">
        <h2>${sim.title}</h2>
        <p class="about">${sim.message}</p>
        <fieldset>
          <legend>${sim.ask}</legend>
          <div class="titles">${answers}</div>
        </fieldset>
        <div class="results" aria-live="polite">
          <ol class="tries">
            <li data-state="${first}"><code dir="ltr">${sim.status[first]}</code><span>${sim.says[first]}</span></li>
          </ol>
          <p class="outcome" data-state="${first}">${sim.result[first]}</p>
        </div>
        <p class="guess">${sim.note} <a href="statuses/">${sim.more}</a></p>
      </form>
    </section>
    <section class="day add">
      <div>
        <h2>${text.add}</h2>
        <p>${text.addLead}</p>
        <p class="more"><a href="install/">${text.start}${icons.forward}</a><a href="pay/">${text.second}${icons.forward}</a></p>
      </div>
      <div class="try">
        <p>${text.choose}</p>
        ${languageSwitch(text, "Laravel ")}
        <div class="command" dir="ltr">${install}${copyButton(text)}</div>
        ${figure(code("pay", 1), text)}
      </div>
    </section>
    <section class="does works">
      <h2>${text.with.title}</h2>
      <p class="lead">${text.with.lead} <a href="gateways/">${text.with.more}${icons.forward}</a></p>
      <ul>
        ${providers.map(([name, en, fa]) => `<li>${logo(name, id === "fa" ? fa : en, id === "fa" ? "../" : "", 44)}<span><strong>${id === "fa" ? fa : en}</strong><code dir="ltr">${name}</code>${credit.includes(name) ? `<em>${text.with.credit}</em>` : ""}</span></li>`).join("\n        ")}
      </ul>
      <p class="honest">${text.with.note}</p>
    </section>
    <section class="does">
      <h2>${text.does}</h2>
      <ul>
        ${features}
      </ul>
      <p class="honest">${text.honest} <a href="live/">${text.honestMore}${icons.forward}</a></p>
    </section>
    <section class="index" id="guide">
      <h2>${text.index}</h2>
      <div>
        ${guide}
      </div>
    </section>
    ${footer(id)}
  </main>`,
  });
}

function docsPage(id, pages, index) {
  const text = languages[id];
  const page = pages[index];
  const { contents, body } = article(page, text);
  const menu = Object.keys(text.groups)
    .map((group) => {
      const items = pages
        .filter((one) => one.group === group)
        .map((one) => `<li><a href="../${one.id}/"${one === page ? ' aria-current="page"' : ""}>${one.title}</a></li>`);
      return `<strong>${group}</strong><ul>${items.join("")}</ul>`;
    })
    .join("\n        ");
  const toc = contents.map(({ title, anchor }) => `<li><a href="#${anchor}">${title}</a></li>`).join("");
  const step = (one, label, kind) =>
    one ? `<a class="${kind}" href="../${one.id}/"><span>${label}</span><strong>${one.title}</strong></a>` : "<span></span>";

  return layout(id, {
    at: `${page.id}/`,
    title: `${text.titles[page.id]} | Laravel Pardakht`,
    headline: text.titles[page.id],
    description: page.summary,
    kind: "docs",
    main: `  <div class="columns">
    <aside id="menu">
      <p class="ways"><a class="all" href="${text.spirket}packages/">${icons.back}${text.packages}</a><!--other--></p>
      <nav aria-label="${text.guide}">
        ${menu}
      </nav>
    </aside>
    <main id="content">
      <p class="crumb"><a href="../" dir="ltr">laravel-pardakht</a><i aria-hidden="true">/</i><span>${page.group}</span></p>
      <h1>${text.titles[page.id]}</h1>
      <p class="lead">${page.summary}</p>
      ${contents.length > 1 ? `<details class="jump"><summary>${text.onPage}</summary><ul>${toc}</ul></details>` : ""}
      <div class="text">
${body}
      </div>
      <p class="help"><a href="${repository}/edit/main/${guides[id]}">${text.edit}</a><a href="${repository}/issues/new?title=${encodeURIComponent(`Docs: ${page.id}`)}">${text.problem}</a><a href="${repository}/blob/main/CHANGELOG.md">${text.changes}</a></p>
      <nav class="steps" aria-label="${text.previousPage} / ${text.nextPage}">${step(pages[index - 1], text.previousPage, "previous")}${step(pages[index + 1], text.nextPage, "next")}</nav>
      ${footer(id)}
    </main>
    <div class="side">
      <button type="button" class="markdown">${icons.copy}<span>${text.markdown}</span></button>
      ${contents.length > 1 ? `<nav class="toc" aria-label="${text.onPage}"><strong>${text.onPage}</strong><ul>${toc}</ul></nav>` : ""}
    </div>
  </div>`,
  });
}

const addresses = [""];
const index = [];
for (const id of Object.keys(languages)) {
  const text = languages[id];
  const root = id === "en" ? docs : path.join(docs, id);
  const pages = pagesOf(id);
  // A Latin word in a Persian line is written between two left-to-right marks. Beside a dot or a dash a browser
  // doesn't obey them, so in a page they become an element that keeps the word's own order.
  const isolate = (html) => html.replace(/(<(script|style|title)\b[\s\S]*?<\/\2>)|(<[^>]*>)|\u200e([^\u200e<>]{1,40})\u200e/g, (all, block, name, tag, word) => block ?? tag ?? `<bdi dir="ltr">${word}</bdi>`);
  const write = (file, content) => {
    fs.mkdirSync(path.dirname(path.join(root, file)), { recursive: true });
    fs.writeFileSync(path.join(root, file), file.endsWith(".html") ? isolate(content) : content);
  };
  const list = pages.map((page) => `- [${text.titles[page.id]}](${text.url}${page.id}/index.md): ${page.summary}`).join("\n");

  write("index.html", homePage(id, pages));
  write("index.md", `# ${text.title}\n\n${text.description}\n\n${text.lead}\n\n${list}\n`);
  pages.forEach((page, at) => {
    write(`${page.id}/index.html`, docsPage(id, pages, at));
    write(`${page.id}/index.md`, markdown(page, text));
    if (id === "en") addresses.push(`${page.id}/`);
  });
  index.push(`## ${text.index}\n\n${list}`);
  write("search.json", JSON.stringify(pages.flatMap((page) => sections(page, article(page, text).body))));
}

// llms.txt lists the pages for language models, as https://llmstxt.org describes.
fs.writeFileSync(
  path.join(docs, "llms.txt"),
  `# ${name}\n\n> ${languages.en.description}\n\n${index.join("\n\n")}\n\n## Source\n\n- [Repository](${repository})\n- Author: ${languages.en.author}\n`,
);

const alternates = (at) =>
  [
    ["en", languages.en.url],
    ["fa", languages.fa.url],
    ["x-default", languages.en.url],
  ]
    .map(([language, url]) => `    <xhtml:link rel="alternate" hreflang="${language}" href="${url}${at}"/>`)
    .join("\n");
fs.writeFileSync(
  path.join(docs, "sitemap.xml"),
  `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${Object.values(languages)
  .flatMap(({ url }) => addresses.map((at) => `  <url>\n    <loc>${url}${at}</loc>\n${alternates(at)}\n  </url>`))
  .join("\n")}
</urlset>
`,
);

// GitHub Pages shows 404.html at any depth, so its links are whole addresses.
fs.writeFileSync(
  path.join(docs, "404.html"),
  `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="robots" content="noindex">
  <title>Page not found | Laravel Pardakht</title>
  <link rel="icon" href="${site}images/icon.svg" type="image/svg+xml">
  <link rel="stylesheet" href="${site}style.css?v=${version}">
</head>
<body class="lost">
  <main>
    <h1>This page was not sent</h1>
    <p><a class="button" href="${site}">Go to the first page${icons.forward}</a></p>
    <p lang="fa" dir="rtl"><a href="${languages.fa.url}">این صفحه وجود ندارد. رفتن به صفحه‌ی اول</a></p>
  </main>
</body>
</html>
`,
);
