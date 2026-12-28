# ☀︎ SunDayType

แอป macOS ฟรีและ Open Source สำหรับแปลงข้อความไทย/อังกฤษที่พิมพ์ผิดแป้น **Thai Kedmanee ↔ US QWERTY** ด้วย Rust + native AppKit ไม่ต้องส่งข้อมูลออกไปประมวลผลผ่าน Cloud

## รุ่น 0.1.0 — Preview

| Mode | Behavior |
| --- | --- |
| Suggest | แสดงผลแนะนำในหน้าต่างของแอป ข้อความที่พิมพ์จริงไม่ถูกแก้แทนโดยอัตโนมัติ |
| EN → TH | แปลงตำแหน่งแป้นโดยตรง เช่น `l;ylfu` → `สวัสดี` |
| TH → EN | แปลงตำแหน่งแป้นกลับ เช่น `แนพพำแะ` → `correct` |
| macOS Services | เลือกข้อความในแอปที่รองรับ แล้วเลือกบริการ SunDayType EN→TH หรือ TH→EN ด้วยตนเอง (integration ยังต้องทดสอบบน GUI จริง) |

เปิดจากเมนูบาร์ ☀︎ Aก วางข้อความ เลือกโหมด ตรวจผลก่อนคัดลอก

**ข้อจำกัด:** Suggest ใช้ lexicon เริ่มต้นขนาดเล็ก จึงไม่ครอบคลุมทุกคำหรือชื่อเฉพาะ ไม่ใช่ระบบ Auto-correct ทั่ว macOS แบบ RightLang ในรุ่นนี้; บริการ Services อาจไม่ปรากฏทุกแอป การแปลงแบบ manual เปลี่ยนทุกตัวที่มี mapping ตามทิศทางที่ผู้ใช้เลือก จึงควรเลือกเฉพาะข้อความผิดแป้น และตรวจผลจาก Preview ก่อนนำไปใช้

## Build

ใช้ Rust 1.75+ และ Xcode Command Line Tools, ไม่มี dependencies ภายนอก

ตัว build script กำหนด deployment target เป็น macOS 13.0 และสร้างแอปตามสถาปัตยกรรมของเครื่องที่ใช้ build (`uname -m`) จึงไม่ใช่ Universal Binary; ยังไม่มีผลทดสอบยืนยันความเข้ากันได้ครบทุกเวอร์ชันหรือทุกสถาปัตยกรรม

```sh
cargo test --locked
bash macos/build.sh
```

ไฟล์ `build/SunDayType.app` เป็น native app ของสถาปัตยกรรมเครื่องที่ใช้ build; script ตรวจ Rust tests, plist, ad-hoc signature และ native bridge self-test โดยไม่ติดตั้งหรือเปิด GUI แอป

สำหรับการใช้งานจริง เปิด .app หลังตรวจแหล่งที่มา รหัสนี้ไม่ได้ลงทะเบียน Apple Developer ID หรือ notarization อาจมี Gatekeeper เตือนเมื่อนำ ZIP ไปยังอีกเครื่อง หากไม่แน่ใจ ให้ build เองจาก commit ที่ตรวจสอบได้ แทนการปิด Gatekeeper

## Privacy by design

- ไม่อ่านการพิมพ์จากโปรแกรมอื่น ไม่ขอ Accessibility/Input Monitoring ไม่มี global event tap
- ไม่มี analytics, network, บัญชี, database, startup item หรือบันทึกข้อความ
- คัดลอกเมื่อผู้ใช้สั่งเท่านั้น; Services รับเฉพาะข้อความที่ผู้ใช้ส่งให้ผ่านระบบ
- Suggest ไม่เปลี่ยน token ที่เป็นตัวเลข รูปทรง URL/อีเมลหรือข้อความที่ไม่เข้าเงื่อนไขง่าย ๆ ไม่ใช่การตรวจจับความลับครบถ้วน
- ข้อมูลในหน้าต่างอยู่ชั่วคราวจนผู้ใช้ล้างหรือปิด ไม่รับประกัน secure memory erasure; ห้ามนำรหัสผ่าน/ข้อมูลผู้ป่วยจริงมาใช้ทดสอบ

## Tests and roadmap

ดู [ROADMAP](docs/ROADMAP.md) และ [SECURITY](docs/SECURITY.md) สำหรับขอบเขตจริงและด่านตรวจรักษาความเป็นส่วนตัวก่อนพัฒนา global correction

## License and attribution

MIT OR Apache-2.0. ตารางปุ่ม Kedmanee ดัดแปลงจาก RightType-mac ตาม revision ที่ระบุใน [NOTICE](NOTICE) โดยเก็บ attribution และ license ของผู้สร้าง ไม่ได้ใช้ dictionary, icons หรือ global keyboard-hook ของ upstream. ไม่มีความเกี่ยวข้องทางการกับ RightType/RightLang.
