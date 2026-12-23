# Perecix Notes – tervek

Ötletek és döntések, amelyek még nincsenek megvalósítva.

## Elkészült, eldöntött

- 1.0.0: a Post-it új neve Perecix Notes. Teljesen újraírt program (Tauri, Svelte, Rust, ugyanaz az alap, mint a Perecix
  Safe-é): saját főablak a böngészős vezérlő helyett, magyar és angol felület, telepítő, automatikus frissítés. A régi
  cetlik, beállítások és a bejelentkezés átkerülnek, a szinkron formátuma nem változott.
- *Elvetve* (fizetős): Apple-aláírás és hitelesítés, Windows-kódaláírás. Ezért első indításkor Macen „Megnyitás
  mindenképp”, Windowson „Futtatás mindenképp” kell.

## Kisebb fejlesztések

- **Rejtett állapot fül**: amíg a cetlik el vannak rejtve, a képernyő szélén egy kis fül („📝 3”)
  jelezné, kattintásra visszahozná őket. (A szürke/áthúzott tálcaikon már kész.)
- *Elvetve*: a „Mind elrejt” automatikus lejárata – nem kell; feloldáskor/felébredéskor visszajönnek.
- **Emlékeztető időponttal**: jobb klikk → Emlékeztető (15 perc / 1 óra / ma 17:00 / holnap 9:00 /
  egyéni); a fejlécben „⏰ holnap 9:00” címke; esedékességkor előugrik, megrázkódik, tálca-értesítés;
  halasztás vagy törlés a címkére kattintva. (Opcionális: időpont felismerése a szövegből.)
- Kattintható linkek a cetliben; napi automatikus biztonsági mentés; kész cetlik takarítása.

## Későbbre félretéve: cetlik megosztása másokkal

Bizonyos cetlik **tartalma** (szöveg) megosztható másokkal, szinkronban. A megjelenés (hely, méret,
szín, láthatóság stb.) mindenkinél saját marad – ezért kell már az 1. lépésben kétfelé bontani az
adatmodellt.

- Kezelés: jobb klikk → **Megosztás…** → e-mail-cím(ek); a fejlécen 👥 ikon (súgó: kikkel, ki
  módosította utoljára); „Megosztás leállítása” / „Kilépés a megosztásból”.
- Egyidejű szerkesztésnél a későbbi nyer, de a felülírt változat megmarad („ütközés” jelzés,
  egy kattintással visszahozható).
- Két lehetséges megvalósítás:
  1. **Megosztott cetlinként egy Drive-fájl** (`drive.file` jogosultság – szintén nem érzékeny), a
     Google saját megosztásával. Nincs szerver; a címzettnek egyszer el kell fogadnia (Google
     fájlválasztó). Ellenőrizni kell, hogy a fájlválasztó működik-e a program ablakában.
  2. **Saját felhő (pl. Firebase)**: kényelmesebb (elfogadás nélkül, szinte azonnal megjelenik),
     de saját projektet kell üzemeltetni, és a megosztott tartalom nálunk tárolódik.
- Nyitott kérdések: a „kész” (✓) állapot közös legyen-e; melyik megvalósítás legyen.
