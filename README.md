# Burhan-Web

إطار ويب أولي مكتوب ببرهان، يجمع بين routing وroute groups وmiddleware وقوالب HTML مع واجهات HTTP/TCP الأصلية الحديثة في Burhan. منطق الإطار والتطبيق والخادم واختبارات loopback كلها ملفات `.burhan`؛ لم تُعدّل نواة Burhan أو أي شيفرة مضيف أخرى.

## المتطلبات

تتطلب أمثلة HTTP بذرة Burhan الرسمية الحديثة على Linux x86-64 عند commit `179f339b885835bfe087f2529ab6566b6f9c1649` أو إصدارًا أحدث يوفّر ABI الشبكة 80–90 وواجهتي Unicode `محرف_رمز` و`رمز_محرف`. النسخة المضمنة في `examples/lib/http.burhan` مقتبسة من `packages/http/http.burhan` في ذلك commit، ومثبت إسناد المصدر في بداية الملف. واجهات TCP أصلية في الـruntime وتُستدعى من Burhan؛ ليست واجهات مشغّل `burhan_logic_engine` القديم.

شغّل `examples/http_server.burhan` ببذرة Burhan الحديثة مع وسيطين: منفذ loopback وإجمالي الطلبات التي يعالجها الخادم (من 1 إلى 64). يسمح الخادم بحد أقصى 8 طلبات على كل اتصال TCP؛ ويغلق الاتصال قبل تجاوز الحد أو عند طلب العميل `Connection: close`. يعرّف المثال `GET /api/v1/health` و`POST /api/v1/echo/:id`، وتنتج route group ذات namespace الاسمين `api.v1.health` و`api.v1.echo`. يمكن استخدام `examples/http_client_regression.burhan` كعميل على المنفذ نفسه.

## ميزات الإطار

- يطابق الموجّه `:name` لمقطع ديناميكي و`*path` لالتقاط بقية المسار؛ يزيل الشرطة اللاحقة، ويميّز التطبيق بين 404 و405.
- `ابن_جدول_المسارات` و`ابن_جدول_مجموعات_المسارات` يرفضان تعارض المسارات والأسماء المكررة قبل التوجيه. تتعارض الأنماط التي قد تطابق path واحدًا للطريقة نفسها أو لطريقة `*`، بما فيها المسارات الثابتة/الديناميكية المتداخلة وwildcard الطرفي. يعيد builder الجدول السليم أو تفاصيل أول تعارض.
- يدعم `param_types` النوع `int` لمعاملات المسار؛ يحوّل الإطار القيمة إلى `typed_params` ويعيد حالة `validation`. النطاق الحالي signed 64-bit، وتُرفض القيمة غير الصحيحة باستجابة `422`.
- ردود `405` من المسارات وmiddleware تحمل ترويسة `Allow`، ويقبل مُسلسِل HTTP الحالة `422 Unprocessable Content`.
- تدعم المجموعات المتداخلة `prefix` و`middleware` و`namespace`. يرث namespace المجموعة الفرعية ويُركّب بالنقاط؛ مثل `api` ثم `v1` ينتج أسماء مثل `api.v1.echo`. تُجمع البادئات والوسائط بالترتيب.
- `شغّل_الوسائط` ينفذ `deny_prefix` و`allow_methods` بالترتيب؛ أول رفض يعيد استجابة، والوسيط غير المعروف يفشل مغلقًا.
- `حلل_معلمات_الاستعلام` يقبل request-target أو query خامًا، يحوّل `+` إلى مسافة، ويفك percent-encoded UTF-8 السليم لمفاتيح وقيم Unicode. يبقى `%2F` مشفرًا داخل مقطع المسار كي لا يغيّر تقسيمه؛ وتبقى escapes المشوهة أو UTF-8 غير الصالح ومحارف التحكم percent-encoded. أول قيمة لمفتاح مكرر تفوز.
- `ولّد_مسار_عكسي` يستعمل الاسم الفريد، ويُرمّز الحروف المحجوزة وUnicode إلى percent-encoded UTF-8. يرفض المعامل المفقود أو غير الصالح، ويفرض أن يكون `*path` في نهاية النمط.
- `املأ_قالب_HTML` يهرب قيم HTML؛ و`قالب_صفحة` يهرب العنوان ويعامل المحتوى الممرر إليه على أنه HTML موثوق من التطبيق.

## HTTP وTCP الأصليان

يستخدم `examples/http_server.burhan` واجهات `شبكة_استمع` و`شبكة_اقبل` و`استقبل_HTTP` و`أجب_HTTP_بالاتصال`. يمرر الطلب المحلل — الطريقة وrequest-target والترويسات والمتن النصي — إلى `examples/lib/http_app.burhan`، الذي يستخرج المسار وquery ويطبق route groups والإطار. يحلل `استقبل_HTTP` أجسام الطلبات بترميز `Content-Length` أو `Transfer-Encoding: chunked`، ويعيد التذييلات المقبولة في الحقل `تذييلات`. يوفر `examples/lib/http.burhan` عميل `اطلب_HTTP` لطلب مستقل، و`اطلب_HTTP_على_اتصال` لإرسال طلب/قراءة رد على socket قائم وإبقائه للردود المستمرة؛ يغلقه عند `Connection: close` أو فشل التبادل.

يختبر `examples/http_loopback_test.burhan` تبادل TCP/HTTP حيًا عبر loopback، ويثبت وصول الطريقة والمسار وquery والرؤوس والمتن العربي، وفك Unicode في المسار والاستعلام، ثم إرسال رد HTTP وقراءته. يرسل `examples/http_keepalive_loopback_test.burhan` عدة طلبات على اتصال TCP واحد، ويتحقق من كل رد، ومن `Connection: close` عند حد الاتصال/الخادم أو طلب الإغلاق، ومن عدم وصول رد إضافي بعد الإغلاق. يختبر `examples/http_chunked_loopback_test.burhan` parser على TCP loopback حقيقي: chunks صحيحة وامتدادات token، وterminator وtrailers، وحجم 65,536 بايت، والمدخل المبتور أو malformed، وتعارض `Content-Length` مع `Transfer-Encoding` وتجاوز حد الحجم. يختبر `examples/http_client_regression.burhan` العميل والخادم كعمليتين منفصلتين لطلب واحد. اختبارات `examples/framework_regression.burhan` تختبر routing وnamespaces وmiddleware وreverse routing وquery/Unicode والحالات المشوهة.

يستخدم `examples/http_keepalive_benchmark.burhan` عميل Burhan لقياس طلبات health تسلسلية على اتصالات keep-alive، بحد أقصى 8 طلبات لكل TCP socket. نُفّذ benchmark فعليًا على loopback لست جولات من 64 طلبًا؛ النتيجة والبيانات التفصيلية في [تقرير القياس](bench/results/http_keepalive_loopback.md).

بُنيت أمثلة HTTP وشُغّلت على Linux x86-64 باستخدام بذرة Burhan الحديثة المذكورة أعلاه. يقبل اختبار keep-alive الوسائط `PORT REQUEST_COUNT limit|close`؛ ويقبل اختبار chunked وسيط `PORT` ويفتح اتصال loopback بنفسه؛ ويقبل benchmark `PORT REQUEST_COUNT` مع تشغيل الخادم أولًا على المنفذ نفسه. توقيت benchmark خارجي حول عملية عميل Burhan لأن الساعة الرتيبة عالية الدقة غير مكشوفة لتطبيق Burhan؛ يشرح التقرير أثر ذلك وحدود الأرقام. تبادل HTTP والخادم والعميل الجديد كلها ببرهان، ولم تُضف شيفرة مضيف أخرى.

## مقارنة FastAPI

يغطي `examples/http_framework_comparison.burhan` ثماني حالات HTTP حية، بينها التحقق من معامل `int` ورفض النص العشري وتجاوز مجال int64، وترويسة `Allow` لردود 405. يعرض `examples/api_twenty_lines.burhan` نموذج API من 20 سطرًا. يوثق [تقرير المتابعة الوظيفية والأداء](bench/results/http_framework_comparison_followup_2026-12-22.md) تطابق الحالات الأساسية واختلاف مجال الأعداد وأجسام أخطاء التحقق: ظل FastAPI أسرع بوسيط 2.03× تسلسليًا و2.17× مع 8 اتصالات. [بيانات المتابعة الخام](bench/results/http_framework_comparison_followup_2026-12-22.csv) محفوظة منفصلة عن [التقرير الأولي](bench/results/http_framework_comparison_2026-12-22.md) و[بياناته](bench/results/http_framework_comparison_2026-12-22.csv).

## الحدود الحالية

هذه واجهات HTTP/1.1 نصية أولية وليست خادم إنتاج. يدعم الخادم keep-alive لطلبات متتابعة على socket نفسه، بحد أقصى 8 طلبات لكل اتصال وإجمالي مضبوط من 1 إلى 64 طلبًا لكل تشغيل؛ يرسل `Connection: close` في الرد الأخير أو إذا طلب العميل الإغلاق. يبقي `اطلب_HTTP_على_اتصال` المقبس مفتوحًا بعد رد keep-alive، ويغلقه عند رد close أو تعذّر التبادل؛ يغلقه المستدعي بعد انتهاء الاستخدام المعتاد. تحليل `chunked` متاح لطلبات `examples/http_server.burhan` فقط: لا تُنتج ردود chunked، وقيم امتداد chunk المقتبسة غير مدعومة. مسار خادم CLI المضيف في `src/main.rs` لم يتغير ولا يقرأ أجسام الطلبات؛ دعم chunked هنا ليس دعمًا لذلك المضيف. لا TLS ولا مصادقة للنظير. يستمع الخادم الأصلي على IPv4 loopback فقط. عميل `اطلب_HTTP` محلي إلى loopback؛ لا DNS، مع وجود واجهة TCP منفصلة للاتصال بعنوان IPv4 رقمي صريح عند الحاجة.

يتطلب تحليل الطلب ترويسة `Host` غير فارغة. يُقرأ الجسم إما من `Content-Length` عشري صالح أو من قيمة واحدة مطابقة لـ`Transfer-Encoding: chunked`؛ وتُرفض الترويسات المكررة، و`Expect`، واجتماع `Content-Length` مع `Transfer-Encoding`، وأي ترميز transfer آخر. حد الجسم 65,536 بايت إجمالًا و4,096 chunk كحد أقصى؛ طول سطر حجم chunk لا يتجاوز 128 بايت، وامتداداته المدعومة token أو `token=value` فقط. تُجمع بايتات كل chunks أولًا ثم يُتحقق من الجسم UTF-8، لذلك يمكن لحد chunk أن يقع داخل محرف متعدد البايتات. التذييلات اختيارية، وتُحد إلى 32 حقلًا و16 KiB، مع رفض حقول framing/routing والتحكم المحظورة. تظل ترويسات البداية محدودة إلى 32 حقلًا و16 KiB. يقبل محلل الطلبات طرقًا محددة وrequest-target محليًا بطول لا يتجاوز 2,048 بايت؛ وتقبل استجابة HTTP أنواع `text/plain` و`application/json` وحالات محددة. عمليات socket لها حدود ومهل زمنية قصيرة بحسب واجهة النواة.

مشغّل `burhan_logic_engine` القديم ومضيف HTTP السابق لا يوفران هذه الواجهات الحديثة؛ لا تستخدمهما لتشغيل أمثلة HTTP/TCP الجديدة. كذلك لا تُتاح هذه الخدمات ضمن حزم BRHAPP1 المقيدة أو BIOS/WASM. لا TLS ولا نشر خدمة عامة ضمن هذا النموذج.

ملف `LICENSE` الموجود محفوظ كما هو (Apache-2.0).
