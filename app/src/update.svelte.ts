import { findUpdate, installUpdate, message } from './api';

/** Looks for newer versions on GitHub and installs them when the learner agrees. */
class Update {
  /** The number of a newer version. */
  version = $state<string>();
  busy = $state(false);
  notice = $state('');
  later = $state(false);

  /** When the app opens. Without internet it says nothing. */
  lookQuietly = async () => void (this.version = await findUpdate().catch(() => undefined));

  look = () =>
    this.run(async () => {
      this.version = await findUpdate();
      this.later = false;
      if (!this.version) this.notice = 'You have the newest version.';
    });

  install = () => this.run(installUpdate);

  private async run(action: () => Promise<void>) {
    if (this.busy) return;
    this.busy = true;
    this.notice = '';
    try {
      await action();
    } catch (e) {
      this.notice = message(e);
    }
    this.busy = false;
  }
}

export const update = new Update();

/** "0.1.0-alpha.3" as "0.1.0 alpha 3" */
export const spoken = (version: string) => version.replace(/-([a-z]+)\./, ' $1 ');
