use super::*;

#[cfg(target_os = "macos")]
#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    /// Creates a new CoreAudio output queue.
    ///
    /// # Arguments
    ///
    /// - `*const AudioStreamBasicDescription` - PCM stream format.
    /// - `extern "C" fn(*mut c_void, *mut c_void, *mut AudioQueueBuffer)` - Buffer fill callback.
    /// - `*mut c_void` - User data pointer.
    /// - `*mut c_void` - Run loop pointer.
    /// - `*const c_void` - Run loop mode.
    /// - `u32` - Flags.
    /// - `*mut *mut c_void` - Destination queue pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueNewOutput(
        in_format: *const AudioStreamBasicDescription,
        in_callback_proc: extern "C" fn(*mut c_void, *mut c_void, *mut AudioQueueBuffer),
        in_user_data: *mut c_void,
        in_callback_run_loop: *mut c_void,
        in_callback_run_loop_mode: *const c_void,
        in_flags: u32,
        out_aq: *mut *mut c_void,
    ) -> i32;
    /// Allocates an audio queue buffer of `in_buffer_byte_size` bytes.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Queue handle.
    /// - `u32` - Capacity in bytes.
    /// - `*mut *mut AudioQueueBuffer` - Output buffer pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueAllocateBuffer(
        in_aq: *mut c_void,
        in_buffer_byte_size: u32,
        out_buffer: *mut *mut AudioQueueBuffer,
    ) -> i32;
    /// Enqueues a filled PCM buffer for playback.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Queue handle.
    /// - `*mut AudioQueueBuffer` - Filled audio buffer.
    /// - `u32` - Packet description count.
    /// - `*const c_void` - Packet descriptions pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueEnqueueBuffer(
        in_aq: *mut c_void,
        in_buffer: *mut AudioQueueBuffer,
        in_num_packet_descs: u32,
        in_packet_descs: *const c_void,
    ) -> i32;
    /// Starts audio playback on the queue.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Queue handle.
    /// - `*const c_void` - Optional start time.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueStart(in_aq: *mut c_void, in_start_time: *const c_void) -> i32;
    /// Stops audio playback on the queue.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Queue handle.
    /// - `u8` - Immediate stop flag.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueStop(in_aq: *mut c_void, in_immediate: u8) -> i32;
    /// Disposes a CoreAudio queue and its buffers.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Queue handle.
    /// - `u8` - Immediate dispose flag.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueDispose(in_aq: *mut c_void, in_immediate: u8) -> i32;
}

/// CoreAudio buffer refill callback that mixes procedural GTA voices into PCM output.
///
/// # Arguments
///
/// - `*mut c_void` - Pointer to `Arc<Mutex<MixerState>>`.
/// - `*mut c_void` - CoreAudio queue handle.
/// - `*mut AudioQueueBuffer` - Buffer to fill and re-enqueue.
#[cfg(target_os = "macos")]
pub(crate) extern "C" fn audio_queue_callback(
    user_data: *mut c_void,
    queue: *mut c_void,
    buf: *mut AudioQueueBuffer,
) {
    if user_data.is_null() || buf.is_null() {
        return;
    }
    unsafe {
        let mixer_ptr: &Arc<Mutex<MixerState>> = &*(user_data as *const Arc<Mutex<MixerState>>);
        let sample_count: usize = ((*buf).m_audio_data_bytes_capacity / 2) as usize;
        let samples: &mut [i16] = from_raw_parts_mut((*buf).m_audio_data as *mut i16, sample_count);
        if let Ok(mut guard) = mixer_ptr.lock() {
            guard.mix_into(samples, SAMPLE_RATE as f32);
        } else {
            samples.fill(0);
        }
        (*buf).m_audio_data_byte_size = (sample_count * 2) as u32;
        let _: i32 = AudioQueueEnqueueBuffer(queue, buf, 0, null());
    }
}
