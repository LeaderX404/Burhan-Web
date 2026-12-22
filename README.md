# Burhan-Web

إطار ويب أولي مكتوب ببرهان، يجمع بين routing وroute groups وmiddleware وقوالب HTML مع واجهات HTTP/TCP الأصلية الحديثة في Burhan. منطق الإطار والتطبيق والخادم واختبارات loopback كلها ملفات `.burhan`؛ لم تُعدّل نواة Burhan أو أي شيفرة مضيف أخرى.

## المتطلبات

تتطلب أمثلة HTTP بذرة Burhan على Linux x86-64 واجهات الشبكة 80–92 وواجهتي readiness والقراءة الفورية ABI 98 و99، إضافة إلى واجهتي Unicode `محرف_رمز` و`رمز_محرف`. الحد الأدنى هو core merge commit [`4e242a97a6e2eb0f2a68c0cc5919b63a6c51542c`](https://github.com/LeaderX404/Burhan/commit/4e242a97a6e2eb0f2a68c0cc5919b63a6c51542c)، الذي يضيف انتظار الجاهزية ABI 98 والقراءة غير الحاجبة ABI 99. النسخة المضمنة في `examples/lib/http.burhan` مقتبسة من `packages/http/http.burhan` في commit `179f339b885835bfe087f2529ab6566b6f9c1649`، ومثبت إسناد المصدر في بداية الملف. واجهات TCP أصلية في الـruntime وتُستدعى من Burhan؛ ليست واجهات مشغّل `burhan_logic_engine` القديم.

شغّل `examples/http_server.burhan` ببذرة Burhan الحديثة مع وسيطين: منفذ loopback وإجمالي الطلبات التي يعالجها الخادم (من 1 إلى 64). يدير event loop listener وحتى 63 اتصال عميل، بحد أقصى 8 طلبات على كل اتصال؛ ويغلق الاتصال عند بلوغ أحد الحدين أو عند طلب العميل `Connection: close`. يعرّف المثال `GET /api/v1/health` و`POST /api/v1/echo/:id`، وتنتج route group ذات namespace الاسمين `api.v1.health` و`api.v1.echo`. يمكن استخدام `examples/http_client_regression.burhan` كعميل على المنفذ نفسه.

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

يستخدم `examples/http_server.burhan` واجهة readiness `شبكة_انتظر_جاهزية` (ABI 98) وواجهة القراءة الفورية غير الحاجبة `شبكة_اقرأ_متاح` (ABI 99) مع listener ومخزن مستقل لكل اتصال. يقرأ event loop البايتات الجاهزة فقط، ثم يحللها تدريجيًا عبر `examples/lib/http_incremental.burhan`؛ ويدعم `Content-Length` و`Transfer-Encoding: chunked` ويحتفظ بالبايتات اللاحقة لطلبات keep-alive. يمرر الطلب المحلل إلى `examples/lib/http_app.burhan` لتطبيق routing وroute groups والإطار. ردود الخادم ما زالت تخرج عبر واجهة الكتابة المتزامنة القائمة. يوفر `examples/lib/http.burhan` عميل `اطلب_HTTP` و`اطلب_HTTP_على_اتصال`.

يختبر `examples/http_nonblocking_loopback_test.burhan` أن اتصالًا ناقصًا لا يمنع معالجة طلبَي `Content-Length` وchunked مكتملين، وأن parser يكمل طلبًا مقسومًا على دفعتين. يختبر `examples/http_loopback_test.burhan` تبادلًا حيًا عبر loopback مع بيانات عربية وUnicode. ويختبر `examples/http_keepalive_loopback_test.burhan` حدّي `limit` و`close`، بينما يغطي `examples/http_chunked_loopback_test.burhan` chunks وtrailers والمدخل المبتور أو malformed وتعارض framing. يختبر `examples/http_client_regression.burhan` العميل والخادم كعمليتين منفصلتين، وتختبر `examples/framework_regression.burhan` routing وnamespaces وmiddleware وreverse routing وquery/Unicode.

يستخدم `examples/http_keepalive_benchmark.burhan` عميل Burhan لقياس طلبات health تسلسلية على اتصالات keep-alive. أمّا القياس المقارن الأحدث للـevent loop مقابل FastAPI، فنتائجه ومنهجيته في [تقرير المتابعة](bench/results/http_event_loop_comparison_mainline_2026-12-22.md) و[CSV الخام](bench/results/http_event_loop_comparison_mainline_2026-12-22.csv). بقيت تقارير المقارنة التاريخية وبياناتها كما هي.

بُنيت أمثلة HTTP وشُغّلت على Linux x86-64 باستخدام بذرة Burhan الحديثة المذكورة أعلاه. يقبل اختبار keep-alive الوسائط `PORT REQUEST_COUNT limit|close`، ويقبل اختبار chunked وسيط `PORT` ويفتح اتصال loopback بنفسه. تبادل HTTP والخادم والعميل واختبارات event loop كلها ملفات `.burhan`؛ ولم تُضف شيفرة مضيف أخرى إلى المستودع.

## مقارنة FastAPI

يغطي `examples/http_framework_comparison.burhan` ثماني حالات HTTP حية، بينها التحقق من معامل `int` ورفض النص العشري وتجاوز مجال int64، وترويسة `Allow` لردود 405. يعرض `examples/api_twenty_lines.burhan` نموذج API من 20 سطرًا. في متابعة event loop ظل FastAPI أسرع بوسيط الإنتاجية 3.04× تسلسليًا و2.82× مع 8 اتصالات. وصلت p99 في Burhan إلى 202.161 ms مع الاتصالات الثماني؛ ويشرح [تقرير المتابعة الجديدة](bench/results/http_event_loop_comparison_mainline_2026-12-22.md) المنهجية والحدود والاختلاف الوظيفي، مع حفظ التقارير التاريخية كما هي.

## الحدود الحالية

هذه واجهات HTTP/1.1 نصية أولية وليست خادم إنتاج. يراقب event loop listener وحتى 63 اتصال عميل ويقرأ حتى 8192 بايتًا عند جاهزية المقبس؛ حد التشغيل 1–64 طلبًا و8 طلبات لكل اتصال. لا يوجد idle timeout، لذا قد يبقى الاتصال الصامت شاغلًا slot حتى الإغلاق أو نهاية التشغيل. تحليل `chunked` متاح لطلبات `examples/http_server.burhan` فقط، ولا تُنتج ردود chunked أو قيم امتداد مقتبسة. مسار خادم CLI المضيف في `src/main.rs` لم يتغير ولا يقرأ أجسام الطلبات. لا TLS ولا مصادقة للنظير؛ يستمع الخادم على IPv4 loopback فقط، ولا يدعم عميل HTTP DNS.

يتطلب تحليل الطلب ترويسة `Host` غير فارغة. يُقرأ الجسم إما من `Content-Length` صالح أو من `Transfer-Encoding: chunked` الوحيد؛ وتُرفض الترويسات المكررة و`Expect` واجتماع framing المتعارض. حد الجسم 65,536 بايت و4,096 chunk؛ سطر حجم chunk حتى 128 بايت، وامتداداته token أو `token=value`. التذييلات حتى 32 حقلًا و16 KiB، ورؤوس البداية حتى 32 حقلًا و16 KiB، وrequest-target المحلي حتى 2,048 بايت. سقف مخزن كل اتصال 640,000 بايت، ودورة الانتظار في event loop حتى 200 ms. القراءة غير حاجبة، لكن إرسال الرد يظل متزامنًا وقد ينتظر حتى مهلة الكتابة القصوى البالغة نحو ثانيتين؛ قارئ بطيء قد يؤخر بقية الاتصالات في loop الواحد.

مشغّل `burhan_logic_engine` القديم ومضيف HTTP السابق لا يوفران هذه الواجهات الحديثة؛ لا تستخدمهما لتشغيل أمثلة HTTP/TCP الجديدة. كذلك لا تُتاح هذه الخدمات ضمن حزم BRHAPP1 المقيدة أو BIOS/WASM. لا TLS ولا نشر خدمة عامة ضمن هذا النموذج.

ملف `LICENSE` الموجود محفوظ كما هو (Apache-2.0).
