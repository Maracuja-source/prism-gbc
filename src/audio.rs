use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use mizu_core::AudioBuffers;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

type Stereo = [f32; 2];
type Queue = Arc<Mutex<VecDeque<Stereo>>>;

pub struct Audio(Option<Output>);

struct Output {
    _stream: Stream,
    online: Arc<AtomicBool>,
    queue: Queue,
    capacity: usize,
    step: f64,
    phase: f64,
    previous: Stereo,
}

impl Audio {
    pub fn new() -> Self {
        Self(Output::open())
    }

    pub fn available(&self) -> bool {
        self.0
            .as_ref()
            .is_some_and(|out| out.online.load(Ordering::Relaxed))
    }

    // Dropping AudioBuffers also drains the APU when muted or offline.
    pub fn push(&mut self, buffers: AudioBuffers<'_>, muted: bool, speed: f64) {
        let Some(out) = &mut self.0 else { return };
        let Ok(mut queue) = out.queue.lock() else {
            return;
        };
        if speed <= 0.0 || muted || !out.online.load(Ordering::Relaxed) {
            queue.clear();
            out.previous = [0.; 2];
            out.phase = 0.;
            return;
        }
        // A short lead absorbs scheduling jitter after startup or an underrun.
        if queue.is_empty() {
            queue.resize(out.capacity / 3, [0.; 2]);
        }
        for pair in buffers.all().as_chunks::<2>().0 {
            // Mizu sums four channels and interleaves right before left.
            let current = [pair[1] * 0.2, pair[0] * 0.2];
            while out.phase < 1. {
                let frame = std::array::from_fn(|i| {
                    out.previous[i] + (current[i] - out.previous[i]) * out.phase as f32
                });
                if queue.len() == out.capacity {
                    queue.pop_front();
                }
                queue.push_back(frame);
                out.phase += out.step * speed;
            }
            out.phase -= 1.;
            out.previous = current;
        }
    }
}

impl Output {
    fn open() -> Option<Self> {
        let device = cpal::default_host().default_output_device()?;
        let supported = device.default_output_config().ok()?;
        let config = supported.config();
        let rate = config.sample_rate.0;
        let capacity = rate as usize * 120 / 1000; // 67 ms of audio per frame at 0.25x, plus lead.
        if config.channels == 0 || capacity < 3 {
            return None;
        }
        let queue = Arc::new(Mutex::new(VecDeque::with_capacity(capacity)));
        let online = Arc::new(AtomicBool::new(true));
        let build = match supported.sample_format() {
            SampleFormat::F32 => stream::<f32>,
            SampleFormat::I16 => stream::<i16>,
            SampleFormat::U16 => stream::<u16>,
            SampleFormat::I32 => stream::<i32>,
            _ => return None,
        };
        let stream = build(&device, &config, queue.clone(), online.clone()).ok()?;
        stream.play().ok()?;
        Some(Self {
            _stream: stream,
            online,
            queue,
            capacity,
            // 70,224 hardware cycles are emulated each 1/60 s.
            step: 44_100.0 * (70_224.0 * 60.0 / 4_194_304.0) / f64::from(rate),
            phase: 0.,
            previous: [0.; 2],
        })
    }
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &StreamConfig,
    queue: Queue,
    online: Arc<AtomicBool>,
) -> Result<Stream, cpal::BuildStreamError> {
    let channels = config.channels as usize;
    device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            data.fill(T::EQUILIBRIUM);
            let Ok(mut queue) = queue.lock() else { return };
            for frame in data.chunks_exact_mut(channels) {
                let Some([left, right]) = queue.pop_front() else {
                    break;
                };
                if channels == 1 {
                    frame[0] = T::from_sample((left + right) * 0.5);
                } else {
                    frame[0] = T::from_sample(left);
                    frame[1] = T::from_sample(right);
                }
            }
        },
        move |_| online.store(false, Ordering::Relaxed),
        None,
    )
}
