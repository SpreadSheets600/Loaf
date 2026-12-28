type Tune = [note: number, at: number, length: number][];

const TUNES = {
  focus: [[392, 0, 0.12], [523, 0.13, 0.12], [659, 0.26, 0.22]],
  break: [[659, 0, 0.14], [784, 0.16, 0.14], [1047, 0.32, 0.18], [784, 0.52, 0.3]],
  done: [[523, 0, 0.12], [659, 0.13, 0.12], [784, 0.26, 0.12], [1047, 0.39, 0.16], [784, 0.56, 0.1], [1047, 0.68, 0.4]],
  stray: [[330, 0, 0.1], [262, 0.12, 0.2]],
} satisfies Record<string, Tune>;

let audio: AudioContext | undefined;

export function play(name: keyof typeof TUNES) {
  audio ??= new AudioContext();
  const now = audio.currentTime + 0.05;
  for (const [note, at, length] of TUNES[name]) {
    const voice = audio.createOscillator();
    const loudness = audio.createGain();
    voice.type = "triangle";
    voice.frequency.value = note;
    loudness.gain.setValueAtTime(0, now + at);
    loudness.gain.linearRampToValueAtTime(0.16, now + at + 0.01);
    loudness.gain.exponentialRampToValueAtTime(0.001, now + at + length);
    voice.connect(loudness).connect(audio.destination);
    voice.start(now + at);
    voice.stop(now + at + length);
  }
}
