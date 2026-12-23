# A programkönyvtár ezeket a neveket keresi (app/src-tauri/src/mobile/native.rs).
-keep class hu.perecix.notes.mobile.Core { *; }

# A WorkManager névből hozza létre ezeket. A 2.9.1 saját szabálya a konstruktort nem említi, a mostani R8 pedig
# ilyenkor kidobja: a kiadott app induláskor leállna.
-keep class * extends androidx.room.RoomDatabase { <init>(); }
-keep class * extends androidx.work.InputMerger { <init>(); }
-keep class * extends androidx.work.ListenableWorker { <init>(android.content.Context, androidx.work.WorkerParameters); }
