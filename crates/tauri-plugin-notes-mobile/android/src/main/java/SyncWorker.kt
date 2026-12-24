package hu.perecix.notes.mobile

import android.content.Context
import androidx.work.BackoffPolicy
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequest
import androidx.work.PeriodicWorkRequest
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import java.util.concurrent.TimeUnit

/** Syncing when the app is not open: from time to time for the widgets, and at once after a local change. */
class SyncWorker(private val ctx: Context, params: WorkerParameters) : Worker(ctx, params) {
    override fun doWork(): Result {
        val again = Core.ready(ctx).sync()
        Surfaces.refresh(ctx)
        return if (again) Result.retry() else Result.success()
    }

    companion object {
        private val online = Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build()

        /** 15 minutes is the most frequent repeat the system allows. */
        fun schedule(ctx: Context, needed: Boolean) {
            val wm = WorkManager.getInstance(ctx)
            if (!needed) {
                wm.cancelUniqueWork("sync")
                return
            }
            val work = PeriodicWorkRequest.Builder(SyncWorker::class.java, 15, TimeUnit.MINUTES).setConstraints(online).build()
            wm.enqueueUniquePeriodicWork("sync", ExistingPeriodicWorkPolicy.KEEP, work)
        }

        /** Without a network it waits until there is one, even if the app was closed meanwhile. */
        fun soon(ctx: Context) {
            val work = OneTimeWorkRequest.Builder(SyncWorker::class.java).setConstraints(online).setBackoffCriteria(BackoffPolicy.EXPONENTIAL, 30, TimeUnit.SECONDS).build()
            WorkManager.getInstance(ctx).enqueueUniqueWork("sync-now", ExistingWorkPolicy.REPLACE, work)
        }
    }
}
