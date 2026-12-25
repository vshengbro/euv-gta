use super::*;

/// Platform-abstracted key-value persistence backend for save slots and game settings.
pub trait SaveBackend {
    /// Reads the raw UTF-8 payload stored under `key`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key name.
    ///
    /// # Returns
    ///
    /// - `Result<String, SaveLoadError>` - Stored payload text or a load error.
    fn read_key(&self, key: &str) -> Result<String, SaveLoadError>;

    /// Atomically writes `payload` under `key`, replacing any existing value.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key name.
    /// - `&str` - Serialized UTF-8 payload to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), SaveLoadError>` - Ok on durable write, or an I/O failure.
    fn write_key(&mut self, key: &str, payload: &str) -> Result<(), SaveLoadError>;

    /// Removes any stored value for `key` if present.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key name.
    fn delete_key(&mut self, key: &str);
}
