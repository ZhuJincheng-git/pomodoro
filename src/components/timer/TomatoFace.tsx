/**
 * Interactive tomato face for the normal timer view.
 *
 * Everything visual and physical is ported from the standalone `tomato.html`
 * reference: a faceted tomato, a paper-like flat palette, spring-based drag
 * deformation, double-click / double-tap regeneration and +/-/0 zoom. The
 * component only renders while the built-in Tomato plugin is enabled.
 */
import { useEffect, useRef } from 'react';

import { useI18n } from '@/i18n';
import {
  TOMATO_PALETTE,
  TOMATO_RAMP,
  TOMATO_TAU,
  TomatoSpring,
  buildTomatoMesh,
  clampTomato,
  projectTomatoMesh,
  randomTomatoConfig,
  type TomatoMesh,
  type TomatoProjection,
} from '@/components/timer/tomato';

/** Reference body radius as a fraction of the shorter stage edge. */
const BODY_RADIUS_RATIO = 0.325;
const BODY_RADIUS_MIN = 90;
const BODY_RADIUS_MAX = 320;
/** Reference drag constants, expressed relative to a 240px body. */
const DRAG_RADIUS = 190;
const DRAG_MAX_OFFSET = 46;
const DRAG_REFERENCE_RADIUS = 240;

/** Whether the OS asks for reduced motion. */
function prefersReducedMotion(): boolean {
  return (
    typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches
  );
}

/** A target is editable when the global +/- shortcuts must not take over. */
function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  const tag = target.tagName;
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable;
}

function drawBody(ctx: CanvasRenderingContext2D, mesh: TomatoMesh, alpha: number): void {
  const px = (index: number): number => mesh.px[index]!;
  const py = (index: number): number => mesh.py[index]!;
  for (const face of mesh.faces) {
    const [a, b, c] = face.tri as readonly [number, number, number];
    ctx.beginPath();
    ctx.moveTo(px(a), py(a));
    ctx.lineTo(px(b), py(b));
    ctx.lineTo(px(c), py(c));
    ctx.closePath();
    ctx.fillStyle = TOMATO_RAMP[face.shade]!;
    ctx.globalAlpha = alpha;
    ctx.fill();
    ctx.globalAlpha = 1;
  }
}

function drawCalyx(ctx: CanvasRenderingContext2D, mesh: TomatoMesh, radius: number): void {
  const hubX = mesh.px[0]!;
  const hubY = mesh.py[0]!;

  ctx.save();
  ctx.globalAlpha = 0.55;
  ctx.fillStyle = TOMATO_PALETTE.cavity;
  ctx.beginPath();
  ctx.ellipse(hubX, hubY + radius * 0.035, radius * 0.185, radius * 0.115, 0, 0, TOMATO_TAU);
  ctx.fill();
  ctx.restore();

  const leaves = 6;
  for (let k = 0; k < leaves; k += 1) {
    const angle = k * (TOMATO_TAU / leaves) + 0.32;
    const length = radius * (0.345 + 0.055 * Math.sin(k * 2.13));
    const width = radius * 0.132;
    const dx = Math.cos(angle);
    const dy = Math.sin(angle) * 0.52;
    const px = -Math.sin(angle);
    const py = Math.cos(angle) * 0.52;
    const x1 = hubX + dx * length * 0.42 + px * width;
    const y1 = hubY + dy * length * 0.42 + py * width;
    const x2 = hubX + dx * length;
    const y2 = hubY + dy * length;
    const x3 = hubX + dx * length * 0.42 - px * width;
    const y3 = hubY + dy * length * 0.42 - py * width;

    ctx.beginPath();
    ctx.moveTo(hubX, hubY);
    ctx.quadraticCurveTo(x1, y1, x2, y2);
    ctx.quadraticCurveTo(x3, y3, hubX, hubY);
    ctx.closePath();
    ctx.fillStyle = k % 2 ? TOMATO_PALETTE.leaf : TOMATO_PALETTE.leafLight;
    ctx.fill();

    ctx.beginPath();
    ctx.moveTo(
      hubX + dx * length * 0.14 - px * width * 0.1,
      hubY + dy * length * 0.14 - py * width * 0.1,
    );
    ctx.lineTo(hubX + dx * length * 0.8, hubY + dy * length * 0.8);
    ctx.lineTo(
      hubX + dx * length * 0.14 + px * width * 0.1,
      hubY + dy * length * 0.14 + py * width * 0.1,
    );
    ctx.closePath();
    ctx.fillStyle = 'rgba(26,22,20,0.16)';
    ctx.fill();
  }

  const tipX = hubX - radius * 0.03;
  const tipY = hubY - radius * 0.25;
  const stemWidth = Math.max(2, radius * 0.02);
  ctx.beginPath();
  ctx.moveTo(hubX - stemWidth * 1.15, hubY + radius * 0.02);
  ctx.quadraticCurveTo(
    hubX - stemWidth * 1.75,
    hubY - radius * 0.145,
    tipX - stemWidth * 0.62,
    tipY,
  );
  ctx.lineTo(tipX + stemWidth * 0.62, tipY);
  ctx.quadraticCurveTo(
    hubX + stemWidth * 1.75,
    hubY - radius * 0.145,
    hubX + stemWidth * 1.15,
    hubY + radius * 0.02,
  );
  ctx.closePath();
  ctx.fillStyle = TOMATO_PALETTE.leafLight;
  ctx.fill();
}

interface TomatoFaceProps {
  /** Only animate while the timer view is the active view. */
  active: boolean;
}

export function TomatoFace({ active }: TomatoFaceProps): React.JSX.Element {
  const { t } = useI18n();
  const stageRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const activeRef = useRef(active);
  const startRef = useRef<() => void>(() => undefined);
  const stopRef = useRef<() => void>(() => undefined);

  useEffect(() => {
    const stage = stageRef.current;
    const canvas = canvasRef.current;
    const context = canvas?.getContext('2d');
    if (!stage || !canvas || !context) {
      return undefined;
    }

    const ctx = context;
    const reducedMotion = prefersReducedMotion();
    let width = 1;
    let height = 1;
    let centerX = 0;
    let centerY = 0;
    let bodyRadius = BODY_RADIUS_MIN;
    let dpr = 1;
    let disposed = false;
    let animationFrame = 0;
    let lastFrame = performance.now();

    const state = {
      pointerX: -9999,
      pointerY: -9999,
      lastClientX: 0,
      lastClientY: 0,
      inside: false,
      dragging: false,
      velocityX: 0,
      velocityY: 0,
      speed: 0,
      breath: Math.random() * TOMATO_TAU,
      swapStartedAt: -99999,
      zoom: 1,
      lastTapAt: 0,
      lastTapX: 0,
      lastTapY: 0,
    };

    const rotation = new TomatoSpring(0, 120, 18);
    const shiftX = new TomatoSpring(0, 120, 18);
    const shiftY = new TomatoSpring(0, 120, 18);
    const squashX = new TomatoSpring(1, 160, 20);
    const squashY = new TomatoSpring(1, 160, 20);
    const springs = [rotation, shiftX, shiftY, squashX, squashY];

    let mesh = buildTomatoMesh(randomTomatoConfig());

    const layout = (): void => {
      const rect = stage.getBoundingClientRect();
      width = Math.max(1, rect.width);
      height = Math.max(1, rect.height);
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      const pixelWidth = Math.round(width * dpr);
      const pixelHeight = Math.round(height * dpr);
      if (canvas.width !== pixelWidth || canvas.height !== pixelHeight) {
        canvas.width = pixelWidth;
        canvas.height = pixelHeight;
      }
      centerX = width / 2;
      centerY = height / 2;
      const shortEdge = Math.min(width, height);
      bodyRadius = clampTomato(
        shortEdge * BODY_RADIUS_RATIO,
        Math.min(BODY_RADIUS_MIN, shortEdge * 0.34),
        BODY_RADIUS_MAX,
      );
    };

    const toLocal = (clientX: number, clientY: number): { x: number; y: number } => {
      const rect = canvas.getBoundingClientRect();
      return { x: clientX - rect.left, y: clientY - rect.top };
    };

    const stopDragging = (): void => {
      state.dragging = false;
      canvas.classList.remove('is-grabbing');
    };

    const onPointerDown = (event: PointerEvent): void => {
      if (event.pointerType === 'mouse' && event.button !== 0) {
        return;
      }
      const local = toLocal(event.clientX, event.clientY);
      state.pointerX = local.x;
      state.pointerY = local.y;
      state.lastClientX = event.clientX;
      state.lastClientY = event.clientY;
      state.inside = true;
      state.dragging = true;
      try {
        canvas.setPointerCapture(event.pointerId);
      } catch {
        // Pointer capture is best effort; the window listeners still track drag.
      }
      canvas.classList.add('is-grabbing');
      event.preventDefault();
    };

    const onPointerMove = (event: PointerEvent): void => {
      const dx = event.clientX - state.lastClientX;
      const dy = event.clientY - state.lastClientY;
      state.velocityX = state.velocityX * 0.55 + dx * 0.45;
      state.velocityY = state.velocityY * 0.55 + dy * 0.45;
      state.speed = Math.hypot(state.velocityX, state.velocityY);
      const local = toLocal(event.clientX, event.clientY);
      state.pointerX = local.x;
      state.pointerY = local.y;
      state.inside =
        state.dragging || (local.x >= 0 && local.x <= width && local.y >= 0 && local.y <= height);
      state.lastClientX = event.clientX;
      state.lastClientY = event.clientY;
    };

    const onPointerUp = (): void => {
      stopDragging();
    };

    const onPointerCancel = (): void => {
      stopDragging();
    };

    const onPointerLeave = (): void => {
      if (!state.dragging) {
        state.inside = false;
      }
    };

    const onDocumentLeave = (): void => {
      state.inside = false;
    };

    const regenerate = (now: number): void => {
      mesh = buildTomatoMesh(randomTomatoConfig());
      state.swapStartedAt = now;
    };

    const onDoubleClick = (event: MouseEvent): void => {
      event.preventDefault();
      regenerate(performance.now());
    };

    const onCanvasPointerUp = (event: PointerEvent): void => {
      if (event.pointerType === 'mouse') {
        return;
      }
      const now = performance.now();
      const local = toLocal(event.clientX, event.clientY);
      if (
        now - state.lastTapAt < 350 &&
        Math.hypot(local.x - state.lastTapX, local.y - state.lastTapY) < 40
      ) {
        regenerate(now);
        state.lastTapAt = 0;
      } else {
        state.lastTapAt = now;
        state.lastTapX = local.x;
        state.lastTapY = local.y;
      }
    };

    const onKeyDown = (event: KeyboardEvent): void => {
      if (!activeRef.current || isEditableTarget(event.target)) {
        return;
      }
      const key = event.key.toLowerCase();
      if (key === '+' || key === '=') {
        state.zoom = clampTomato(state.zoom + 0.05, 0.75, 1.4);
      } else if (key === '-' || key === '_') {
        state.zoom = clampTomato(state.zoom - 0.05, 0.75, 1.4);
      } else if (key === '0') {
        state.zoom = 1;
      }
    };

    const onContextMenu = (event: MouseEvent): void => {
      event.preventDefault();
    };

    const update = (dt: number): void => {
      const deformation = clampTomato(state.speed / 2400, 0, 1);
      if (state.dragging && state.inside) {
        rotation.target = clampTomato(state.velocityX / 2400, -1, 1) * ((3 * Math.PI) / 180);
        shiftX.target = clampTomato((state.pointerX - centerX) / (bodyRadius * 1.2), -1, 1) * 0.34;
        shiftY.target = clampTomato((state.pointerY - centerY) / (bodyRadius * 1.2), -1, 1) * 0.22;
        squashX.target = 1 + deformation * 0.1;
        squashY.target = 1 - deformation * 0.075;
      } else {
        rotation.target = 0;
        shiftX.target = 0;
        shiftY.target = 0;
        squashX.target = 1;
        squashY.target = 1;
      }

      const half = dt / 2;
      for (const spring of springs) {
        spring.step(half);
        spring.step(half);
      }

      const dragScale = bodyRadius / DRAG_REFERENCE_RADIUS;
      const dragRadius = DRAG_RADIUS * dragScale;
      const dragOffset = DRAG_MAX_OFFSET * dragScale;
      const velocityLength = Math.hypot(state.velocityX, state.velocityY);
      const velX = velocityLength > 1 ? state.velocityX / velocityLength : 0;
      const velY = velocityLength > 1 ? state.velocityY / velocityLength : 0;

      if (state.dragging && state.inside && !reducedMotion) {
        const follow = 1 - Math.exp(-dt * 11);
        for (let i = 0; i < mesh.n; i += 1) {
          const ddx = mesh.px[i]! - state.pointerX;
          const ddy = mesh.py[i]! - state.pointerY;
          const distance = Math.hypot(ddx, ddy);
          let targetX = 0;
          let targetY = 0;
          if (distance < dragRadius) {
            const influence = 1 - distance / dragRadius;
            const magnitude = dragOffset * influence ** 1.5;
            const ux = distance > 0.001 ? ddx / distance : 0;
            const uy = distance > 0.001 ? ddy / distance : 0;
            const directionX = ux * 0.62 + velX * 0.38;
            const directionY = uy * 0.62 + velY * 0.38;
            const directionLength = Math.hypot(directionX, directionY) || 1;
            targetX = (directionX / directionLength) * magnitude;
            targetY = (directionY / directionLength) * magnitude;
          }
          mesh.dx[i] = mesh.dx[i]! + (targetX - mesh.dx[i]!) * follow;
          mesh.dy[i] = mesh.dy[i]! + (targetY - mesh.dy[i]!) * follow;
        }
      } else {
        const sub = dt / 2;
        for (let pass = 0; pass < 2; pass += 1) {
          for (let i = 0; i < mesh.n; i += 1) {
            for (const axis of [0, 1]) {
              const displacement = axis ? mesh.dy : mesh.dx;
              const velocity = axis ? mesh.vy : mesh.vx;
              const acceleration = -180 * displacement[i]! - 16 * velocity[i]!;
              velocity[i] = velocity[i]! + acceleration * sub;
              displacement[i] = displacement[i]! + velocity[i]! * sub;
            }
          }
        }
        if (reducedMotion) {
          for (let i = 0; i < mesh.n; i += 1) {
            mesh.dx[i] = 0;
            mesh.dy[i] = 0;
            mesh.vx[i] = 0;
            mesh.vy[i] = 0;
          }
        }
      }

      if (!reducedMotion) {
        state.breath += (dt * TOMATO_TAU) / 6.5;
      }
      state.speed *= Math.exp(-dt * 6.5);
      state.velocityX *= Math.exp(-dt * 6.5);
      state.velocityY *= Math.exp(-dt * 6.5);
    };

    const draw = (now: number): void => {
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, width, height);

      const motion = reducedMotion ? 0 : 1;
      const breathScale = 1 + 0.009 + 0.009 * Math.sin(state.breath) * motion;
      const breathX = Math.cos(state.breath * 0.62) * 2 * motion;
      const breathY = Math.sin(state.breath * 0.48) * 2 * motion;

      let alpha = 1;
      const swapAge = now - state.swapStartedAt;
      if (swapAge >= 0 && swapAge < 360) {
        alpha = clampTomato(swapAge / 360, 0, 1);
      }

      const projection: TomatoProjection = {
        bodyR: bodyRadius,
        scale: breathScale,
        zoom: state.zoom,
        rot: rotation.value,
        shX: shiftX.value,
        shY: shiftY.value,
        sqX: squashX.value,
        sqY: squashY.value,
        ox: centerX + breathX,
        oy: centerY + breathY,
      };
      projectTomatoMesh(mesh, projection);

      ctx.globalAlpha = alpha;
      drawBody(ctx, mesh, alpha);
      ctx.globalAlpha = alpha;
      drawCalyx(ctx, mesh, bodyRadius * breathScale * state.zoom);
      ctx.globalAlpha = 1;
    };

    let running = false;
    const loop = (now: number): void => {
      if (disposed || !running) {
        return;
      }
      const dt = Math.min((now - lastFrame) / 1000, 1 / 30);
      lastFrame = now;
      update(dt);
      draw(now);
      animationFrame = window.requestAnimationFrame(loop);
    };

    const start = (): void => {
      if (disposed || running) {
        return;
      }
      running = true;
      lastFrame = performance.now();
      animationFrame = window.requestAnimationFrame(loop);
    };

    const stop = (): void => {
      running = false;
      window.cancelAnimationFrame(animationFrame);
    };

    startRef.current = start;
    stopRef.current = stop;

    layout();
    const resizeObserver = new ResizeObserver(layout);
    resizeObserver.observe(stage);
    window.addEventListener('resize', layout);
    window.addEventListener('pointermove', onPointerMove);
    window.addEventListener('pointerup', onPointerUp);
    window.addEventListener('pointercancel', onPointerCancel);
    window.addEventListener('keydown', onKeyDown);
    canvas.addEventListener('pointerdown', onPointerDown);
    canvas.addEventListener('pointerup', onCanvasPointerUp);
    canvas.addEventListener('pointerleave', onPointerLeave);
    canvas.addEventListener('dblclick', onDoubleClick);
    canvas.addEventListener('contextmenu', onContextMenu);
    document.addEventListener('mouseleave', onDocumentLeave);

    if (activeRef.current) {
      start();
    }

    return () => {
      disposed = true;
      stop();
      startRef.current = () => undefined;
      stopRef.current = () => undefined;
      resizeObserver.disconnect();
      window.removeEventListener('resize', layout);
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerup', onPointerUp);
      window.removeEventListener('pointercancel', onPointerCancel);
      window.removeEventListener('keydown', onKeyDown);
      canvas.removeEventListener('pointerdown', onPointerDown);
      canvas.removeEventListener('pointerup', onCanvasPointerUp);
      canvas.removeEventListener('pointerleave', onPointerLeave);
      canvas.removeEventListener('dblclick', onDoubleClick);
      canvas.removeEventListener('contextmenu', onContextMenu);
      document.removeEventListener('mouseleave', onDocumentLeave);
      canvas.classList.remove('is-grabbing');
    };
  }, []);

  useEffect(() => {
    activeRef.current = active;
    if (active) {
      startRef.current();
    } else {
      stopRef.current();
    }
  }, [active]);

  return (
    <div ref={stageRef} className="tomato-stage" title={t('timer.tomatoHint')}>
      <canvas
        ref={canvasRef}
        className="tomato-canvas"
        role="img"
        aria-label={t('timer.tomatoAria')}
      />
    </div>
  );
}
