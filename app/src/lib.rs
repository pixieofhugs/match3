// Android only: the Gradle build loads this crate as a cdylib (`build-android.sh`); desktop builds use main.rs as the bin.
// Included at the crate root (not a submodule) so `crate::jewel` paths resolve as they do in the bin.
#[cfg(target_os = "android")]
include!("main.rs");
