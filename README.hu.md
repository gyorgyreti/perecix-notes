# Perecix Notes

[In English](README.md)

Cetlik a képernyődön, minden ablak felett, Windowsra és macOS-re, és ugyanazok a cetlik az androidos telefonodon.
Magyarul és angolul.

- `crates/notes-core` – a mag: adatmodell, tárolás, összefésülés, a régi adatok átvétele, elrendezés (Rust, tesztekkel)
- `app/src-tauri` – az alkalmazás (Tauri 2): cetliablakok, tálcaikon, gyorsbillentyűk, szinkron, frissítés; a telefonos
  rész a `src/mobile` mappában
- `app/src` – a felület (Svelte + TypeScript): a cetli és a főablak, a telefoné a `phone` mappában
- `crates/tauri-plugin-notes-mobile` – az androidos widgetek, értesítések és a háttérszinkron (Kotlin)
- [perecix-common](https://github.com/gyorgyreti/perecix-common) – ami a Perecix appokban közös (a fül a képernyő szélén, a főablak és a beállítások elemei, a logó, a
  színek, a frissítés, az indítás a rendszerrel), az külön tárhelyen van
- `.github/workflows` – a GitHub ezekkel építi és adja ki a telepítőket

## Telepítés

### Windows

1. A **Releases** oldalról (https://github.com/gyorgyreti/perecix-notes/releases/latest) töltsd le a
   `Perecix.Notes_…_x64-setup.exe`-t, és indítsd el. A program nincs aláírva, ezért a Windows (SmartScreen) elsőre
   figyelmeztet: **További információ → Futtatás mindenképp**.
2. Rendszergazdai jog nem kell: a saját felhasználód mappájába települ (`%LOCALAPPDATA%\Perecix Notes`).

Az adatok helye: `%APPDATA%\Perecix Notes`. **Eltávolítás:** Gépházban az alkalmazások között; a cetlik mappája
megmarad.

### macOS (Apple Silicon és Intel)

1. A **Releases** oldalról töltsd le a `.dmg`-t, nyisd meg, és húzd a **Perecix Notes**-t az **Applications** mappára.
2. **Első indítás:** a program nincs Apple-tanúsítvánnyal aláírva. Kattints duplán → **Kész**, majd
   **Rendszerbeállítások → Adatvédelem és biztonság** → **Megnyitás mindenképp**. Ezt csak egyszer kell.
3. A program a menüsorban fut (Dock-ikon nincs). Az adatok helye: `~/Library/Application Support/Perecix Notes`.

### Android (7.0-tól)

1. A telefonon a **Releases** oldalról töltsd le a `perecix-notes-….apk`-t, és nyisd meg. Az Android elsőre megkérdezi,
   telepíthet-e a böngésző alkalmazást: ezt engedélyezni kell.
2. Jelentkezz be azzal a Google-fiókkal, amelyet a gépeden is használsz, vagy kezdd Google nélkül.

- **Tábla:** koppintásra írhatsz a cetlire, a ✓ kipipálja, hosszú nyomásra jön a típus, a szín, a
  betűméret, a dőlés, az összecsukás és a törlés.
- **A kezdőképernyőn:** egy cetli a saját alakjában, vagy az összes görgethető listában. A ✓ ott is működik.
- **Emlékeztető:** percre pontosan jön egy értesítés, rajta **Kész** és **Később** gombbal, akkor is, ha az app nem fut.
- **Megosztás más appból:** bármelyik appban oszd meg a szöveget vagy a linket, válaszd az **Új cetli**t, és már cetli is.
- **Elöl tartom:** a cetli értesítésként kint marad, a zárolt képernyőn is olvashatóan. A **Leveszem** gomb veszi le.
- **Szinkron:** amíg az app nyitva van, másodpercek alatt átér; a widgetek legalább 15 percenként frissülnek, ezt az
  Android korlátozza. Net nélkül is lehet írni, a változás később megy fel.
- A gépen beállított helyet, méretet és átlátszóságot a telefon nem módosítja.

### Frissítés

A program induláskor és 6 óránként megnézi, van-e újabb verzió. Ha van, a főablak tetején megjelenik egy sáv:
**Frissítés most**. A cetlik és a beállítások megmaradnak, a program magától újraindul. Csak a saját aláírókulccsal
készült frissítést fogadja el.

## Átállás a régi Post-it programról

A program korábbi neve Post-it volt. Az első indításkor a Perecix Notes:

- leállítja a futó régi programot, és átveszi a cetliket, a beállításokat, a Google-bejelentkezést és az automatikus
  indítást (a telepített és a forrásból, `start.bat`-tal futtatott változatból is);
- magyar marad akkor is, ha a rendszer más nyelvű (a Beállításokban átváltható);
- a régi program fájljait nem módosítja és nem törli.

A régi program ezután eltávolítható. A vezérlő böngészős oldala és a helyi HTTP API megszűnt.

Ami a régi nevén maradt: a Drive rejtett mappájában lévő fájl (`postit.json`). Emiatt a régi és az új program is
ugyanazokat a cetliket látja, amíg nem minden gépen állsz át.

## Használat

**A fül:** a képernyő szélén egy kis fül ül. Ha ráviszed az egeret: új cetli, a cetlik elrejtése vagy megjelenítése, az
átkattintható mód, és a ceruza, amely a főablakot nyitja meg. Bármelyik képernyő bármelyik szélére húzhatod;
pontosan ott marad, ahol húzás közben látod, a többi Perecix app füle pedig helyet ad neki (amelyiket csak arrébb tolta, az visszarugózik a helyére). Jobb kattintással vagy a tálcaikon menüjéből rejthető el.

**A cetlin**

- Mozgatás: fogd meg bárhol, és húzd. Írás: kattints rá. Kilépés az írásból: Esc vagy kattintás máshova. Minden
  magától mentődik.
- Átméretezés: a felhajtott jobb alsó sarokkal. Forgatás: görgetés a fejlécen (Shifttel finomabban).
- `✓` kész (kizöldül és eltűnik, a főablak **Kész** oldaláról visszahozható), `×` elrejtés (az üres cetlit végleg törli).
- Összecsukás egy sorba: dupla kattintás a fejlécen; ugyanez nyitja ki.
- Jobb klikk: típus, emlékeztető, szín, forgatás, átlátszóság, betűméret, mindig felül, összecsukás, elrejtés, törlés.

**Típusok:** az üres cetli megkérdezi, mi legyen. Ha egyszerűen írni kezdesz, standard lesz. A típus később is
megváltoztatható, a szöveg megmarad.

- **Standard:** szöveg.
- **Lista:** pipálható elemek, például bevásárláshoz. Enterre jön a következő, a bal oldali pontokkal áthúzható, az `×`
  törli. A kipipált elem elszürkül, és a helyén marad.
- **Időpont:** amire egy adott napon és órában emlékeztetni kell, egyszer vagy ismétlődve (naponta, hétköznap, hetente,
  havonta, évente, vagy például 2 hetente).

- **Komplex:** formázott szöveg címekkel, listákkal, táblázatokkal, képekkel és hivatkozásokkal. Amíg írsz bele, egy
  kétsoros sáv van a cetli mellett: az elsőben a betűtípus, a méret, a félkövér, a színek és hasonlók, a másodikban a stílus,
  az igazítás, a listák, a táblázat, a kép és a hivatkozás. A hivatkozást kattintás nyitja meg, írás közben Ctrl+kattintás.
  Amíg a kurzor táblázatban van, egy harmadik sor is van: sor és oszlop beszúrása, áthelyezése és törlése, fejléc, cellák
  összevonása, szétbontása és színe. A cetlinél szélesebb táblázat magában görgethető.

**Emlékeztető** bármelyik típusú cetlire tehető. Amikor eljön az ideje, a cetli előjön, összecsukva vagy elrejtve is, és
felül marad, amíg a **Kész** vagy a **Később** gombra nem kattintasz; a Későbbnél megadod, mennyi idő múlva vagy pontosan
mikor szóljon. Az idő mindig a helyi óra szerint értendő.

**Kuka:** a törölt cetli 30 napig a főablak **Kuka** oldalán marad, onnan visszahozható.

**A főablakban** (kattintás a tálcaikonra vagy a Dockra, vagy a program újbóli indítása): az összes cetli (az elrejtett
halványan) és a kész cetlik, keresés, a megjelenés beállítása, és a **Rendezés**: rács, szín szerint, lépcsőzetes, jobb oldali oszlop, felső sor,
parafatábla, kiegyenesítés. Ha egy cetli képernyőn kívülre kerül (például lehúztál egy monitort), induláskor
visszakerül.

**Elrejtés:** a **Mind elrejt** ideiglenes, a cetlik egyenkénti láthatósága nem változik. Amíg el vannak rejtve, a
tálcaikon szürke és áthúzott. A gép feloldásakor és ébredéskor maguktól visszajönnek.

**Átkattintható mód:** a kattintás átmegy a cetliken a mögöttük lévő ablakokra, és az egér körül átlátszóvá válnak.

### Gyorsbillentyűk

| | Windows | macOS |
|---|---|---|
| Új cetli az egér mellett | Win+Shift+N | Ctrl+Cmd+N |
| Minden cetli elrejtése, visszahozása | Win+Shift+H | Ctrl+Cmd+H |
| Átkattintható mód | Win+Shift+K | Ctrl+Cmd+K |

A **Beállítások → Gyorsbillentyűk** oldalon más is választható, vagy kikapcsolható; ott látszik az is, ha egy másik
program már lefoglalta. Ctrl+Alt kombináció szándékosan nincs: magyar billentyűzeten az AltGr ugyanaz.

## Szinkron Google-fiókkal

**Beállítások → Szinkron → Bejelentkezés Google-lel.** A cetlik szövege, típusa, emlékeztetője, „kész” állapota, színe, mérete, forgatása,
betűmérete, átlátszósága és „mindig felül” beállítása közös a gépeid között. A **hely** és a láthatóság gépenként
külön marad.

- Az adatok a saját Google Drive-od **rejtett alkalmazásmappájába** kerülnek. A program semmi mást nem lát a
  Drive-odból (`drive.appdata` jogosultság).
- Ha ugyanazt a cetlit két gépen is módosítod, a későbbi változat marad meg; a szöveg és a megjelenés külön
  szinkronizálódik. A törlésre 90 napig emlékszik.
- A típus, az emlékeztető, az összecsukás és a kuka külön fájlban van (`notes-extras.json`), így az 1.3 előtti verziójú
  gép vagy telefon sem rontja el. A lista ott ☐ és ☑ jeles szövegként látszik, a komplex cetli a sima szövegével; ha azt ott
  átírják, a változatlan részek formázása megmarad. A cellák színét az 1.4 és az 1.5 nem ismeri: ha ott módosítják a cetlit,
  a szín elvész.
- Helyi módosítás után kb. 1 másodpercen belül feltölt, és 10 másodpercenként megnézi, változott-e a Drive-on lévő
  fájl (változás után egy ideig sűrűbben).
- A bejelentkezés a rendszer kulcstárába kerül. Kijelentkezéskor csak erről a gépről törlődik; teljes visszavonás:
  Google-fiók → Biztonság → Harmadik féltől származó alkalmazások.
- Minden Google-fióknak saját cetlijei vannak. A gép legelső bejelentkezésekor a meglévő (fiók nélküli) cetlik ahhoz a
  fiókhoz kerülnek.

## Fejlesztés

Kell hozzá Rust, Node.js 22, és a [Tauri előfeltételei](https://v2.tauri.app/start/prerequisites/).

```
cd app
npm install
npx tauri dev                 # futtatás
npm run check                 # a felület ellenőrzése
npm run build && cargo test   # tesztek
cargo build -p perecix-notes --features drive,tauri/custom-protocol
python3 app/test/drive.py target/debug/perecix-notes   # a valódi app füle, saját cetlikkel
python3 app/test/notes.py target/debug/perecix-notes   # a listái, emlékeztetői, az összecsukás és a kuka
npx tauri build               # telepítő
```

Linuxon a program fejlesztéshez elindul, de nem támogatott.

**Android:** az APK-t a **Build** munkafolyamat építi, és emulátoron ki is próbálja (`.github/scripts/android-trial.py`).
A kiadáshoz két titkos beállítás kell: `ANDROID_KEYSTORE` (a kulcstár base64-ben, a benne lévő kulcs neve `perecix-notes`)
és `ANDROID_KEYSTORE_PASSWORD`. A kulcsot őrizd meg: más kulccsal aláírt frissítést az Android nem telepít, ezért a
**Release** munkafolyamat megáll, ha a kulcs nem a már kiadott APK-é.

- **Szövegek:** a felületé `app/src/lib/i18n.ts`, a menüké és hibáké `app/src-tauri/src/i18n.rs`. Minden szöveg
  mindkét nyelven kell; ha egy hiányzik, a típusellenőrzés vagy a teszt jelzi.
- **Arculat:** a logó és a színek szabályai a [perecix](https://github.com/gyorgyreti/perecix) tároló README-jében.
- **Google-kliens:** a szinkronhoz szükséges OAuth-klienst az építéskor a `GOOGLE_CLIENT_JSON` környezeti változó adja
  (GitHubon titkos beállítás), a kódban nincs benne. Enélkül a `google_client.json` a program adatmappájából töltődik be.

### Kiadás

1. A pull requestben emeld a verziószámot az `app/src-tauri/tauri.conf.json`-ban, az `app/package.json`-ban és a gyökér
   `Cargo.toml`-ban (és a két lock fájlban).
2. A **Build** munkafolyamat minden rendszer telepítőjét egyszerre építi meg és próbálja ki. Ha zöld, olvaszd be.
3. Told fel a `v<verzió>` címkét a `main` ágon. A **Release** munkafolyamat pontosan a kipróbált fájlokat adja ki: aláírja a
   frissítőcsomagokat, ellenőriz minden aláírást, és megnézi, hogy a telepített programok megkapják-e a frissítést. Semmi
   nem épül újra, kivéve, ha közben más is került a `main` ágra. Ha már csak a Mac hiányzik, mert sokáig vár szabad gépre,
   öt perc múlva a többi kijön, és a Mac fájljai később kerülnek ugyanabba a kiadásba; addig a Maceken nem jelenik meg a
   frissítés.

**Melyik szám nő** (X.Y.Z): az X, ha valami megszokott dolog megszűnik, vagy a cetliket az előző verzió már nem tudja
megnyitni; az Y új funkciónál; a Z javításnál és szövegváltozásnál.

**Milyen mély a próba:** az utolsó kiadás óta változott fájlok döntik el (`.github/scripts/scope.py`), mert egy Z verzió
lehet egy kijavított szó, de egy kijavított szinkron is:

- csak szöveg és fordítás: elkészülnek és ellenőrzöttek a telepítők, és a programnak minden rendszeren el kell indulnia;
- csak a felület vagy csak a telefon saját képernyői: ezek próbái is;
- minden más (mentés, szinkron, bejelentkezés, frissítő), új X vagy Y, vagy ha nem dönthető el: minden próba.

#### Építés a saját Macünkön

A GitHub ingyenes Mac gépei lassúak, és néha egy sincs szabad. A `.github/scripts/build-here.sh` a saját Macünkön, egyszerre
készíti el a Mac telepítőjét és az APK-t, lefuttatja a teszteket és emulátorokban az androidos próbákat, majd a fájlokat
átadja a Buildnek:

1. Commitolj, majd indítsd el a `.github/scripts/build-here.sh`-t. Néhány másodperc múlva kiírja, hogy „push now”.
2. Told fel az ágat, és nyisd meg a pull requestet. A Build látja, hogy a Mac dolgozik, maga csak a windowsos telepítőt
   készíti el, és vár.
3. A Build a GitHub egy tiszta Macjén kipróbálja a Mac telepítőjét, és aláírja az APK-t. A beolvasztás és a kiadás ugyanaz,
   mint fent.

Ha a gép ki van kapcsolva, nincs teendő: a Build mindent maga készít el, csak lassabban. Ha a script hibázik, a Buildnél a
*Re-run all jobs* ugyanezt teszi. Hetente kétszer a Build amúgy is mindent maga készít el.

A gépen nincs aláíró kulcs, és semmi olyan nem fut rajta, amit a GitHub indíthatna: csak az, amit ott kézzel indítanak.
**Másvalaki pull requestjén soha ne indítsd el.**

Egyszer kell hozzá, minden a `~/.perecix-build` mappában (a rendszerbe és a parancssor beállításaiba nem kerül semmi):
`rustup` és `cargo` a Mac és az Android célrendszereivel, egy JDK 17 a `jdk`-ban, az androidos eszközök az `sdk`-ban
(parancssori eszközök, platform tools, platform és build tools, NDK, emulátor, az `android-35;google_apis;arm64-v8a`
rendszerkép), és a `google_client.json`. `--no-hand` nélkül egy bejelentkezett `gh` is.

#### Építés a saját PC-nken

A `.github/scripts/build-here-windows.sh` ugyanez windowsos gépre: elkészíti a windowsos telepítőt és az APK-t, emulátorokban
lefuttatja az androidos próbákat, majd átadja a fájlokat. A Build közben elkészíti a Mac telepítőjét, egy tiszta gépen
kipróbálja a windowsost, és aláírja az APK-t; a kiadás most is megjelenhet, mielőtt a Mac elkészül. Commitolj, indítsd el
PowerShellből, és ha kiírja, hogy „push now”, told fel az ágat:

```
& "$env:ProgramFiles\Git\bin\bash.exe" .github/scripts/build-here-windows.sh
```

A telepítőt a PC nem próbálja ki: az ott telepített Notes cetlijeinek mappájába írna. Amit fent az
aláíró kulcsról, a mások pull requestjéről és a hibákról írtunk, itt is érvényes. Ugyanazon a tartalmon a két gép közül csak az
egyik dolgozzon.

Egyszer kell hozzá, minden a `~/.perecix-build` mappában (vagy a `PERECIX_BUILD`-ben megadottban): `rustup` és `cargo` az
Android célrendszereivel (`aarch64`, `armv7`), egy JDK 17 a `jdk`-ban, az androidos eszközök az `sdk`-ban, mint a
Macen, de az `android-35;google_apis;x86_64` rendszerképpel, `jq` és egy bejelentkezett `gh` a `bin`-ben, és a
`google_client.json`. Magára a gépre Git, Node 22, Python 3, a Visual Studio C++ eszközei kellenek, és a Windows szolgáltatásai
között bekapcsolt *Windows Hypervisor Platform*, mert ezen fut az emulátor.

## Licenc

MIT
