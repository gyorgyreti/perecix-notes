// What the time is, for the texts that depend on it ("tomorrow 9:00"). It moves on every few seconds.
let time = $state(new Date());
setInterval(() => (time = new Date()), 5000);

export const now = () => time;
