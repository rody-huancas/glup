import { describe, expect, it } from 'vitest';
import { naturalOrder } from '@/modules/actions/utils/naturalOrder';

const inFolder = (names: string[]): string[] => names.map((name) => `C:\\Audios\\${name}`);

describe('naturalOrder', () => {
  it('compares the numbers in a name as numbers', () => {
    expect(naturalOrder(inFolder(['audio 10.ogg', 'audio 2.ogg', 'audio 1.ogg']))).toEqual(inFolder(['audio 1.ogg', 'audio 2.ogg', 'audio 10.ogg']));
  });

  it('puts in order a drop that starts with the file that was grabbed', () => {
    expect(naturalOrder(inFolder(['WhatsApp 10.19.57.ogg', 'WhatsApp 10.19.05.ogg', 'WhatsApp 10.19.31.ogg']))).toEqual(
      inFolder(['WhatsApp 10.19.05.ogg', 'WhatsApp 10.19.31.ogg', 'WhatsApp 10.19.57.ogg']),
    );
  });

  it('ignores capitals and accents, and goes by the name before the folder', () => {
    expect(naturalOrder(['D:\\b\\Zeta.mp3', 'C:\\z\\ándale.mp3', 'C:\\a\\Beta.mp3'])).toEqual(['C:\\z\\ándale.mp3', 'C:\\a\\Beta.mp3', 'D:\\b\\Zeta.mp3']);
  });

  it('leaves the list it was given as it was', () => {
    const paths = inFolder(['b.mp3', 'a.mp3']);
    naturalOrder(paths);
    expect(paths).toEqual(inFolder(['b.mp3', 'a.mp3']));
  });
});
