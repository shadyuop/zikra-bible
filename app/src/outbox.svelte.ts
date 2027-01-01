import { call, message } from './api';

const device = /Android [\d.]+|iPhone|iPad|Windows|Mac/.exec(navigator.userAgent)?.[0] ?? '';

/** Feedback for the makers of the app. It is kept first, so that it isn't lost without internet. */
class Outbox {
  /** What is being written. It stays if the window is closed by mistake. */
  text = $state('');
  name = $state('');
  state = $state<'writing' | 'sending' | 'sent' | 'waiting'>('writing');
  problem = $state('');

  send = async () => {
    this.state = 'sending';
    this.problem = '';
    try {
      await call('keep_message', { text: this.text, name: this.name, version: __APP_VERSION__, device });
    } catch (e) {
      this.problem = message(e);
      this.state = 'writing';
      return;
    }
    this.text = '';
    this.state = (await this.left()) ? 'waiting' : 'sent';
  };

  sendQuietly = async () => {
    const left = await this.left();
    if (!left && this.state === 'waiting') this.state = 'sent';
  };

  private left = () => call('send_messages', {}).catch(() => 1);
}

export const outbox = new Outbox();
