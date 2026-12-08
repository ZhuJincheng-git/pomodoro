/**
 * Celebration choreographies rendered by the transparent overlay window.
 * Same choreographies as the public canvas-confetti demo library linked from
 * the plugin documentation.
 */
import type confetti from 'canvas-confetti';

export type CelebrationFire = ReturnType<typeof confetti.create>;

const RAINBOW = ['#ff0000', '#ff8c00', '#ffff00', '#00ff00', '#0080ff', '#8000ff'];
const CANDY = [
  '#ff69b4',
  '#ff1493',
  '#dc143c',
  '#00ff00',
  '#32cd32',
  '#ffd700',
  '#00bfff',
  '#9370db',
];

function schedule(delayMs: number, callback: () => void): void {
  window.setTimeout(callback, delayMs);
}

function burst(fire: CelebrationFire, options: confetti.Options): void {
  void fire(options);
}

function confettiRain(fire: CelebrationFire): void {
  for (let index = 0; index < 10; index += 1) {
    schedule(index * 100, () => {
      burst(fire, {
        particleCount: 18,
        startVelocity: 30,
        spread: 360,
        ticks: 120,
        origin: { x: Math.random(), y: Math.random() - 0.2 },
        colors: ['#26ccff', '#a25afd', '#ff5e7e', '#88ff5a', '#fcff42', '#ffa62d', '#ff36ff'],
      });
    });
  }
}

function fireworks(fire: CelebrationFire): void {
  const explosions = [
    { x: 0.25, y: 0.3 },
    { x: 0.75, y: 0.3 },
    { x: 0.5, y: 0.18 },
    { x: 0.2, y: 0.52 },
    { x: 0.8, y: 0.52 },
  ];
  explosions.forEach((origin, index) => {
    schedule(index * 190, () => {
      burst(fire, {
        particleCount: 56,
        startVelocity: 45,
        spread: 105,
        origin,
        colors: [
          '#ff6b6b',
          '#4ecdc4',
          '#45b7d1',
          '#f9ca24',
          '#f0932b',
          '#eb4d4b',
          '#6c5ce7',
          '#fd79a8',
        ],
      });
    });
  });
}

function rainbowCelebration(fire: CelebrationFire): void {
  const palettes = [
    ['#ff0000', '#ff4500', '#ff8c00'],
    ['#ffff00', '#9acd32', '#00ff00'],
    ['#00ffff', '#0080ff', '#0000ff'],
    ['#8000ff', '#ff00ff', '#ff1493'],
  ];
  palettes.forEach((colors, index) => {
    schedule(index * 150, () => {
      burst(fire, {
        particleCount: 48,
        spread: 90,
        startVelocity: 42,
        origin: { x: 0.2 + index * 0.2, y: 0.42 + (index % 2) * 0.2 },
        colors,
      });
    });
  });
}

function goldCoins(fire: CelebrationFire): void {
  burst(fire, {
    particleCount: 90,
    spread: 55,
    startVelocity: 42,
    origin: { y: 0.4 },
    colors: ['#ffd700', '#ffff00', '#ffa500', '#daa520'],
    shapes: ['circle'],
    scalar: 0.9,
    gravity: 1.2,
    drift: 0.1,
  });
  schedule(300, () => {
    burst(fire, {
      particleCount: 34,
      spread: 100,
      startVelocity: 32,
      origin: { x: 0.2, y: 0.2 },
      colors: ['#fff700', '#ffef00', '#ffd700'],
      shapes: ['star', 'circle'],
      scalar: 0.7,
    });
  });
  schedule(500, () => {
    burst(fire, {
      particleCount: 34,
      spread: 100,
      startVelocity: 32,
      origin: { x: 0.8, y: 0.2 },
      colors: ['#fff700', '#ffef00', '#ffd700'],
      shapes: ['star', 'circle'],
      scalar: 0.7,
    });
  });
}

function matrixRain(fire: CelebrationFire): void {
  for (let index = 0; index < 15; index += 1) {
    schedule(index * 90, () => {
      burst(fire, {
        particleCount: 12,
        startVelocity: 18,
        spread: 12,
        angle: 270,
        origin: { x: 0.08 + index * 0.055, y: 0 },
        colors: ['#00ff00', '#00cc00', '#008800', '#00ff41', '#39ff14'],
        shapes: ['square'],
        scalar: 0.45,
        gravity: 0.5,
        drift: 0,
      });
    });
  }
  schedule(800, () => {
    burst(fire, {
      particleCount: 70,
      startVelocity: 16,
      spread: 180,
      angle: 270,
      origin: { y: -0.1 },
      colors: ['#00ff00', '#39ff14'],
      shapes: ['square'],
      scalar: 0.35,
      gravity: 0.3,
    });
  });
}

function spaceWormhole(fire: CelebrationFire): void {
  for (let index = 0; index < 12; index += 1) {
    schedule(index * 80, () => {
      const angle = (index * 30) % 360;
      burst(fire, {
        particleCount: 22,
        startVelocity: 62,
        spread: 15,
        angle,
        origin: { x: 0.5, y: 0.5 },
        colors: ['#ffffff', '#ccccff', '#9999ff', '#6666ff', '#0000ff'],
        shapes: ['circle'],
        scalar: 0.65,
        gravity: 0.1,
        drift: Math.cos((angle * Math.PI) / 180) * 0.1,
      });
    });
  }
  schedule(1000, () => {
    burst(fire, {
      particleCount: 90,
      startVelocity: 82,
      spread: 360,
      origin: { x: 0.5, y: 0.5 },
      colors: ['#ffffff', '#e6e6ff', '#ccccff'],
      shapes: ['star', 'circle'],
      scalar: 1.35,
      gravity: 0.2,
    });
  });
}

function dragonBreath(fire: CelebrationFire): void {
  const breathPoints = [
    { x: 0.2, y: 0.82 },
    { x: 0.5, y: 0.9 },
    { x: 0.8, y: 0.82 },
  ];
  breathPoints.forEach((origin, index) => {
    schedule(index * 150, () => {
      burst(fire, {
        particleCount: 60,
        startVelocity: 72,
        spread: 45,
        angle: 45 + index * 30,
        origin,
        colors: ['#ff4500', '#ff6347', '#ff0000', '#dc143c', '#8b0000'],
        shapes: ['circle'],
        scalar: 0.9,
        gravity: -0.3,
        drift: Math.random() * 0.2 - 0.1,
      });
    });
    schedule(index * 150 + 200, () => {
      burst(fire, {
        particleCount: 28,
        startVelocity: 42,
        spread: 80,
        angle: 60 + index * 20,
        origin: { x: origin.x, y: origin.y - 0.1 },
        colors: ['#ffd700', '#ffff00', '#ff8c00'],
        shapes: ['star', 'circle'],
        scalar: 0.5,
        gravity: 0.8,
      });
    });
  });
}

function quantumExplosion(fire: CelebrationFire): void {
  burst(fire, {
    particleCount: 130,
    startVelocity: 100,
    spread: 360,
    origin: { x: 0.5, y: 0.5 },
    colors: ['#00ffff', '#0080ff', '#4169e1', '#1e90ff'],
    shapes: ['circle'],
    scalar: 0.35,
    gravity: 0.1,
    drift: 0.2,
  });
  schedule(220, () => {
    for (let index = 0; index < 8; index += 1) {
      burst(fire, {
        particleCount: 16,
        startVelocity: 82,
        spread: 5,
        angle: index * 45,
        origin: { x: 0.5, y: 0.5 },
        colors: ['#ffffff', '#00ffff', '#1e90ff'],
        shapes: ['star'],
        scalar: 0.8,
        gravity: 0.05,
      });
    }
  });
  schedule(500, () => {
    burst(fire, {
      particleCount: 80,
      startVelocity: 50,
      spread: 360,
      origin: { x: 0.5, y: 0.5 },
      colors: ['#ffffff', '#00ffff', '#4169e1'],
      shapes: ['circle'],
      scalar: 1.1,
      gravity: 0.2,
    });
  });
}

function galaxySpiral(fire: CelebrationFire): void {
  for (let arm = 0; arm < 3; arm += 1) {
    for (let step = 0; step < 8; step += 1) {
      schedule(arm * 100 + step * 50, () => {
        const spiralAngle = arm * 120 + step * 15;
        const distance = 0.1 + step * 0.05;
        burst(fire, {
          particleCount: 14,
          startVelocity: 30 + step * 5,
          spread: 20,
          angle: spiralAngle + 90,
          origin: {
            x: 0.5 + Math.cos((spiralAngle * Math.PI) / 180) * distance,
            y: 0.5 + Math.sin((spiralAngle * Math.PI) / 180) * distance,
          },
          colors: ['#ffffff', '#fffacd', '#f0e68c', '#dda0dd', '#9370db'],
          shapes: ['star', 'circle'],
          scalar: 0.75,
          gravity: 0.02,
          drift: Math.cos((spiralAngle * Math.PI) / 180) * 0.05,
        });
      });
    }
  }
  schedule(1200, () => {
    burst(fire, {
      particleCount: 110,
      startVelocity: 60,
      spread: 360,
      origin: { x: 0.5, y: 0.5 },
      colors: ['#ffff00', '#ffd700', '#ff8c00'],
      shapes: ['star'],
      scalar: 1.1,
      gravity: 0.1,
    });
  });
}

function candyShower(fire: CelebrationFire): void {
  for (let index = 0; index < 12; index += 1) {
    schedule(index * 140, () => {
      burst(fire, {
        particleCount: 18,
        startVelocity: 24,
        spread: 30,
        angle: 270,
        origin: { x: Math.random(), y: -0.1 },
        colors: CANDY,
        shapes: ['circle', 'square'],
        scalar: 0.95,
        gravity: 1.5,
        drift: (Math.random() - 0.5) * 0.1,
      });
    });
  }
  schedule(2000, () => {
    burst(fire, {
      particleCount: 110,
      startVelocity: 52,
      spread: 120,
      origin: { x: 0.5, y: 0.7 },
      colors: CANDY,
      shapes: ['star'],
      scalar: 1.3,
      gravity: 0.8,
    });
  });
}

function lightningStorm(fire: CelebrationFire): void {
  const strikes = [
    { x: 0.2, y: 0.1 },
    { x: 0.8, y: 0.15 },
    { x: 0.5, y: 0.05 },
    { x: 0.3, y: 0.2 },
    { x: 0.7, y: 0.1 },
  ];
  strikes.forEach((origin, index) => {
    schedule(index * 120, () => {
      burst(fire, {
        particleCount: 40,
        startVelocity: 100,
        spread: 15,
        angle: 270,
        origin,
        colors: ['#ffffff', '#e6e6ff', '#ccccff', '#9999ff'],
        shapes: ['square'],
        scalar: 0.35,
        gravity: 0.8,
        drift: (Math.random() - 0.5) * 0.3,
      });
    });
    schedule(index * 120 + 60, () => {
      burst(fire, {
        particleCount: 28,
        startVelocity: 82,
        spread: 45,
        angle: 225 + Math.random() * 90,
        origin: { x: origin.x, y: origin.y + 0.1 },
        colors: ['#ffff00', '#ffffff', '#e6e6ff'],
        shapes: ['star'],
        scalar: 0.9,
        gravity: 0.5,
      });
    });
  });
  schedule(800, () => {
    burst(fire, {
      particleCount: 150,
      startVelocity: 120,
      spread: 360,
      origin: { x: 0.5, y: 0.3 },
      colors: ['#ffffff', '#ffff00', '#e6e6ff'],
      shapes: ['star', 'circle'],
      scalar: 1.8,
      gravity: 0.4,
    });
  });
}

function auroraDance(fire: CelebrationFire): void {
  const palettes = [
    ['#00ff00', '#32cd32', '#7fff00'],
    ['#ff69b4', '#ff1493', '#da70d6'],
    ['#00bfff', '#1e90ff', '#87ceeb'],
    ['#9370db', '#8a2be2', '#dda0dd'],
  ];
  for (let wave = 0; wave < 4; wave += 1) {
    schedule(wave * 300, () => {
      for (let index = 0; index < 10; index += 1) {
        schedule(index * 50, () => {
          const x = index * 0.1;
          burst(fire, {
            particleCount: 14,
            startVelocity: 30,
            spread: 25,
            angle: 45 + Math.sin(x * Math.PI) * 30,
            origin: { x, y: 0.3 + Math.sin(x * Math.PI * 2) * 0.2 },
            colors: palettes[wave],
            shapes: ['circle'],
            scalar: 1,
            gravity: -0.1,
            drift: Math.sin(x * Math.PI) * 0.1,
          });
        });
      }
    });
  }
  schedule(1500, () => {
    burst(fire, {
      particleCount: 120,
      startVelocity: 60,
      spread: 180,
      angle: 90,
      origin: { x: 0.5, y: 0.8 },
      colors: ['#00ff00', '#ff69b4', '#00bfff', '#9370db'],
      shapes: ['star', 'circle'],
      scalar: 1.5,
      gravity: -0.2,
    });
  });
}

function pixelExplosion(fire: CelebrationFire): void {
  const palette = [
    '#ff0000',
    '#00ff00',
    '#0000ff',
    '#ffff00',
    '#ff00ff',
    '#00ffff',
    '#ffffff',
    '#ffa500',
    '#800080',
    '#008000',
  ];
  for (let layer = 0; layer < 5; layer += 1) {
    schedule(layer * 100, () => {
      burst(fire, {
        particleCount: 60,
        startVelocity: 60 + layer * 15,
        spread: 72,
        angle: 90,
        origin: { x: 0.5, y: 0.5 },
        colors: palette,
        shapes: ['square'],
        scalar: 0.8 + layer * 0.2,
        gravity: 0.8,
      });
    });
  }
  schedule(800, () => {
    const positions = [
      { x: 0.2, y: 0.4 },
      { x: 0.4, y: 0.3 },
      { x: 0.6, y: 0.4 },
      { x: 0.8, y: 0.3 },
    ];
    positions.forEach((origin, index) => {
      schedule(index * 150, () => {
        burst(fire, {
          particleCount: 34,
          startVelocity: 42,
          spread: 30,
          angle: 90,
          origin,
          colors: palette.slice(0, 6),
          shapes: ['square'],
          scalar: 0.65,
          gravity: 1.2,
        });
      });
    });
  });
}

/** Effect id → choreography. */
export const CELEBRATION_FX: Record<string, (fire: CelebrationFire) => void> = {
  'classic-burst': (fire) =>
    burst(fire, {
      particleCount: 220,
      spread: 72,
      origin: { y: 0.6 },
      colors: RAINBOW,
    }),
  'confetti-rain': confettiRain,
  fireworks,
  'rainbow-celebration': rainbowCelebration,
  'gold-coins': goldCoins,
  'matrix-rain': matrixRain,
  'space-wormhole': spaceWormhole,
  'dragon-breath': dragonBreath,
  'quantum-explosion': quantumExplosion,
  'galaxy-spiral': galaxySpiral,
  'candy-shower': candyShower,
  'lightning-storm': lightningStorm,
  'aurora-dance': auroraDance,
  'pixel-explosion': pixelExplosion,
};
