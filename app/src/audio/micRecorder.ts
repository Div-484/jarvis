// Local-only microphone PCM capture, 16 kHz downsampling, mono 16-bit PCM WAV encoding,
// and RMS energy Voice Activity Detection (VAD). Zero network access; tracks always released on stop/cancel.

export const TARGET_SAMPLE_RATE = 16000;
const MAX_RECORD_MS = 30000;
const VAD_SPEECH_RMS_THRESHOLD = 0.025;
const VAD_SILENCE_STOP_MS = 1200;

export function computeRms(samples: Float32Array): number {
  if (samples.length === 0) return 0;
  let sumSq = 0;
  for (let i = 0; i < samples.length; i++) {
    const s = samples[i];
    sumSq += s * s;
  }
  return Math.sqrt(sumSq / samples.length);
}

export function downsampleTo16kHz(input: Float32Array, inputRate: number): Float32Array {
  if (inputRate === TARGET_SAMPLE_RATE || input.length === 0) {
    return input;
  }
  const ratio = inputRate / TARGET_SAMPLE_RATE;
  const outLen = Math.max(1, Math.round(input.length / ratio));
  const out = new Float32Array(outLen);
  let offsetBuffer = 0;
  for (let i = 0; i < outLen; i++) {
    const nextOffset = Math.min(input.length, Math.round((i + 1) * ratio));
    let accum = 0;
    let count = 0;
    for (let j = offsetBuffer; j < nextOffset; j++) {
      accum += input[j];
      count++;
    }
    out[i] = count > 0 ? accum / count : input[Math.min(offsetBuffer, input.length - 1)];
    offsetBuffer = nextOffset;
  }
  return out;
}

export function encodeMono16BitWav(samples: Float32Array, sampleRate = TARGET_SAMPLE_RATE): Uint8Array {
  const dataBytes = samples.length * 2;
  const buf = new ArrayBuffer(44 + dataBytes);
  const view = new DataView(buf);

  const writeStr = (offset: number, s: string) => {
    for (let i = 0; i < s.length; i++) {
      view.setUint8(offset + i, s.charCodeAt(i));
    }
  };

  writeStr(0, "RIFF");
  view.setUint32(4, 36 + dataBytes, true);
  writeStr(8, "WAVE");
  writeStr(12, "fmt ");
  view.setUint32(16, 16, true); // PCM chunk size
  view.setUint16(20, 1, true); // Uncompressed PCM format
  view.setUint16(22, 1, true); // Mono
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true); // byte rate = sampleRate * channels * bytesPerSample
  view.setUint16(32, 2, true); // block align
  view.setUint16(34, 16, true); // bits per sample
  writeStr(36, "data");
  view.setUint32(40, dataBytes, true);

  let offset = 44;
  for (let i = 0; i < samples.length; i++) {
    const clamped = Math.max(-1, Math.min(1, samples[i]));
    view.setInt16(offset, clamped < 0 ? clamped * 0x8000 : clamped * 0x7fff, true);
    offset += 2;
  }
  return new Uint8Array(buf);
}

export interface MicRecorderOptions {
  vadEnabled: boolean;
  onLevel?: (rms: number) => void;
  onAutoStop?: (wavBytes: Uint8Array, durationMs: number) => void;
}

export class MicRecorder {
  private stream: MediaStream | null = null;
  private ctx: AudioContext | null = null;
  private source: MediaStreamAudioSourceNode | null = null;
  private processor: ScriptProcessorNode | null = null;
  private chunks: Float32Array[] = [];
  private sampleRate = TARGET_SAMPLE_RATE;
  private startedAt = 0;
  private sawSpeech = false;
  private lastSpeechAt = 0;
  private maxTimer: number | null = null;
  private active = false;
  private onAutoStop?: (wavBytes: Uint8Array, durationMs: number) => void;

  get isRecording(): boolean {
    return this.active;
  }

  async start(opts: MicRecorderOptions): Promise<void> {
    if (this.active) return;
    if (typeof navigator === "undefined" || !navigator.mediaDevices?.getUserMedia) {
      throw new Error("Microphone capture is not available in this environment.");
    }

    this.onAutoStop = opts.onAutoStop;
    this.chunks = [];
    this.sawSpeech = false;

    try {
      this.stream = await navigator.mediaDevices.getUserMedia({
        audio: {
          channelCount: 1,
          echoCancellation: true,
          noiseSuppression: true,
          autoGainControl: true,
        },
      });
    } catch (err) {
      const name = (err as { name?: string })?.name ?? "";
      if (name === "NotAllowedError" || name === "PermissionDeniedError") {
        throw new Error("Microphone permission denied. Allow mic access in OS settings.");
      }
      if (name === "NotFoundError" || name === "DevicesNotFoundError") {
        throw new Error("No microphone device found. Text chat still works offline.");
      }
      throw new Error(`Microphone failed to start: ${String(err)}`);
    }

    const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    this.ctx = new AudioCtx();
    this.sampleRate = this.ctx.sampleRate || 48000;
    this.source = this.ctx.createMediaStreamSource(this.stream);
    this.processor = this.ctx.createScriptProcessor(4096, 1, 1);

    this.startedAt = performance.now();
    this.lastSpeechAt = this.startedAt;
    this.active = true;

    this.processor.onaudioprocess = (ev) => {
      if (!this.active) return;
      const input = ev.inputBuffer.getChannelData(0);
      const copy = new Float32Array(input.length);
      copy.set(input);
      this.chunks.push(copy);

      const rms = computeRms(copy);
      opts.onLevel?.(Math.min(1, rms * 4));

      const now = performance.now();
      if (rms >= VAD_SPEECH_RMS_THRESHOLD) {
        this.sawSpeech = true;
        this.lastSpeechAt = now;
      } else if (opts.vadEnabled && this.sawSpeech && now - this.lastSpeechAt >= VAD_SILENCE_STOP_MS) {
        const result = this.stop();
        if (result) {
          this.onAutoStop?.(result.wavBytes, result.durationMs);
        }
      }
    };

    this.source.connect(this.processor);
    // Connect to destination with zero gain? ScriptProcessorNode requires a sink in WebKit/Chromium;
    // leaving output buffer silent avoids any feedback howl.
    this.processor.connect(this.ctx.destination);

    this.maxTimer = window.setTimeout(() => {
      if (!this.active) return;
      const result = this.stop();
      if (result) {
        this.onAutoStop?.(result.wavBytes, result.durationMs);
      }
    }, MAX_RECORD_MS);
  }

  stop(): { wavBytes: Uint8Array; durationMs: number } | null {
    if (!this.active) return null;
    const durationMs = Math.round(performance.now() - this.startedAt);
    const merged = this.mergeChunks();
    this.cleanup();
    if (merged.length === 0) return null;
    const resampled = downsampleTo16kHz(merged, this.sampleRate);
    return {
      wavBytes: encodeMono16BitWav(resampled, TARGET_SAMPLE_RATE),
      durationMs,
    };
  }

  cancel(): void {
    this.chunks = [];
    this.cleanup();
  }

  private mergeChunks(): Float32Array {
    let total = 0;
    for (const c of this.chunks) total += c.length;
    const out = new Float32Array(total);
    let offset = 0;
    for (const c of this.chunks) {
      out.set(c, offset);
      offset += c.length;
    }
    this.chunks = [];
    return out;
  }

  private cleanup(): void {
    this.active = false;
    if (this.maxTimer != null) {
      window.clearTimeout(this.maxTimer);
      this.maxTimer = null;
    }
    try {
      this.processor?.disconnect();
      this.source?.disconnect();
      if (this.processor) this.processor.onaudioprocess = null;
    } catch {
      /* ignore disconnect errors */
    }
    this.processor = null;
    this.source = null;
    if (this.stream) {
      for (const track of this.stream.getTracks()) {
        track.stop();
      }
      this.stream = null;
    }
    if (this.ctx) {
      void this.ctx.close().catch(() => undefined);
      this.ctx = null;
    }
  }
}
