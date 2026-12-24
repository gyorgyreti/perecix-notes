# The program library looks for these names (app/src-tauri/src/mobile/native.rs).
-keep class hu.perecix.notes.mobile.Core { *; }

# WorkManager creates these by name. 2.9.1's own rule does not mention the constructor, and the current R8
# throws it away then: the released app would stop at start.
-keep class * extends androidx.room.RoomDatabase { <init>(); }
-keep class * extends androidx.work.InputMerger { <init>(); }
-keep class * extends androidx.work.ListenableWorker { <init>(android.content.Context, androidx.work.WorkerParameters); }
