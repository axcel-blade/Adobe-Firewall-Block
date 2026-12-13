# Adding an App

1. Find the app's main program in its folder under `Program Files\Adobe`, such
   as `Photoshop.exe`. Pick the program that stays open while you use the app,
   not a launcher or updater.
2. Add its file name to `MAIN_PROGRAMS` in `src/products.rs`. If a folder
   contains several listed programs, the first one in the list is used.
3. Run the tool and choose **Scan for installed Adobe apps**. Check that the app
   appears with the right path.
4. Add the app to the supported apps in the [README](../README.md).

The scanner looks up to four folders below the app's own folder.

Don't add Adobe's licensing, sign-in or update services. This tool leaves them
alone on purpose.
