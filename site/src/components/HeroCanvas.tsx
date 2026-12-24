import { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import Ola from "ola";
import { PauseIcon, PlayIcon } from "./Icons";

interface HeroCanvasProps {
  theme: "dark" | "light";
  activeScope: "active" | "dual" | "pool";
}

export function HeroCanvas({ theme, activeScope }: HeroCanvasProps) {
  const wrapRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [paused, setPaused] = useState(() =>
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
  const [failed, setFailed] = useState(false);
  const pausedRef = useRef(paused);
  const themeRef = useRef(theme);
  const scopeRef = useRef(activeScope);
  pausedRef.current = paused;
  themeRef.current = theme;
  scopeRef.current = activeScope;

  useEffect(() => {
    const wrap = wrapRef.current;
    const canvas = canvasRef.current;
    if (!wrap || !canvas) return;
    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true });
    } catch {
      setFailed(true);
      return;
    }

    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    const w = wrap.clientWidth || 480;
    const h = wrap.clientHeight || 360;
    renderer.setSize(w, h, false);

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(34, w / h, 0.1, 60);
    camera.position.set(0, 0.9, 7.6);
    camera.lookAt(0, 0, 0);

    const ambient = new THREE.AmbientLight(0xffffff, theme === "dark" ? 0.65 : 1.0);
    const key = new THREE.DirectionalLight(0xa7f3d0, 1.35);
    key.position.set(5, 6, 7);
    const rim = new THREE.DirectionalLight(0x10b981, 0.85);
    rim.position.set(-5, -4, 4);
    scene.add(ambient, key, rim);

    const rig = new THREE.Group();
    scene.add(rig);

    const ring5h = new THREE.Mesh(
      new THREE.TorusGeometry(1.15, 0.13, 18, 64, Math.PI * 1.48),
      new THREE.MeshStandardMaterial({ color: 0x10b981, metalness: 0.45, roughness: 0.25 })
    );
    ring5h.name = "ring5h";

    const ring7dMat = new THREE.MeshStandardMaterial({ color: 0x38bdf8, metalness: 0.45, roughness: 0.28, transparent: true, opacity: 0.9 });
    const ring7d = new THREE.Mesh(
      new THREE.TorusGeometry(1.62, 0.11, 18, 72, Math.PI * 1.72),
      ring7dMat
    );
    ring7d.name = "ring7d";
    ring7d.position.z = -0.18;

    const ringPoolMat = new THREE.MeshStandardMaterial({ color: 0xfbbf24, metalness: 0.45, roughness: 0.3, transparent: true, opacity: 0.85 });
    const ringPool = new THREE.Mesh(
      new THREE.TorusGeometry(2.08, 0.085, 16, 80, Math.PI * 1.25),
      ringPoolMat
    );
    ringPool.name = "ringPool";
    ringPool.position.z = -0.36;

    const ticks = new THREE.Group();
    for (let i = 0; i < 24; i++) {
      const a = (i / 24) * Math.PI * 2;
      const tick = new THREE.Mesh(
        new THREE.BoxGeometry(0.035, i % 6 === 0 ? 0.22 : 0.12, 0.04),
        new THREE.MeshStandardMaterial({ color: 0x64748b, metalness: 0.3, roughness: 0.5 })
      );
      tick.position.set(Math.cos(a) * 2.42, Math.sin(a) * 2.42, -0.45);
      tick.rotation.z = a - Math.PI / 2;
      ticks.add(tick);
    }

    const centerDial = new THREE.Mesh(
      new THREE.CylinderGeometry(0.55, 0.55, 0.16, 36),
      new THREE.MeshStandardMaterial({ color: 0x1e293b, metalness: 0.6, roughness: 0.32 })
    );
    centerDial.rotation.x = Math.PI / 2;

    rig.add(ring5h, ring7d, ringPool, ticks, centerDial);

    const makeSpin = (name: string, axis: "z" | "y", angle: number, dur: number) => {
      const q0 = new THREE.Quaternion();
      const q1 = new THREE.Quaternion().setFromEuler(
        axis === "z" ? new THREE.Euler(0, 0, angle) : new THREE.Euler(0, angle, 0)
      );
      const q2 = new THREE.Quaternion().setFromEuler(
        axis === "z" ? new THREE.Euler(0, 0, angle * 2) : new THREE.Euler(0, 0, 0)
      );
      return new THREE.QuaternionKeyframeTrack(
        `${name}.quaternion`,
        [0, dur / 2, dur],
        [q0.x, q0.y, q0.z, q0.w, q1.x, q1.y, q1.z, q1.w, q2.x, q2.y, q2.z, q2.w]
      );
    };

    const mixer = new THREE.AnimationMixer(rig);
    const clip = new THREE.AnimationClip("quota-rings", 8, [
      makeSpin("ring5h", "z", Math.PI, 8),
      makeSpin("ring7d", "z", -Math.PI * 0.65, 8),
      makeSpin("ringPool", "z", Math.PI * 0.4, 8),
    ]);
    mixer.clipAction(clip).play();
    mixer.update(1.2);

    const pointer = Ola({ x: 0, y: 0 }, 240);
    const onMove = (e: PointerEvent) => {
      const r = wrap.getBoundingClientRect();
      pointer.x = Math.max(-1, Math.min(1, ((e.clientX - r.left) / Math.max(r.width, 1)) * 2 - 1));
      pointer.y = Math.max(-1, Math.min(1, ((e.clientY - r.top) / Math.max(r.height, 1)) * 2 - 1));
    };
    window.addEventListener("pointermove", onMove, { passive: true });

    let inView = true;
    const io = new IntersectionObserver((es) => { inView = es[0]?.isIntersecting ?? true; }, { threshold: 0.05 });
    io.observe(wrap);

    const clock = new THREE.Clock();
    const renderLoop = () => {
      const dt = Math.min(clock.getDelta(), 0.05);
      ambient.intensity = themeRef.current === "dark" ? 0.65 : 1.05;
      ring7dMat.opacity = scopeRef.current === "active" ? 0.2 : 0.92;
      ringPoolMat.opacity = scopeRef.current === "pool" ? 0.92 : 0.16;
      if (!pausedRef.current && inView && !document.hidden) {
        mixer.update(dt);
        rig.rotation.y = pointer.x * 0.28;
        rig.rotation.x = pointer.y * -0.18;
      }
      renderer.render(scene, camera);
    };

    renderer.render(scene, camera);
    if (!document.hidden) renderer.setAnimationLoop(renderLoop);

    const onVis = () => {
      if (document.hidden) renderer.setAnimationLoop(null);
      else { clock.getDelta(); renderer.setAnimationLoop(renderLoop); }
    };
    document.addEventListener("visibilitychange", onVis);

    const fitCamera = (cw: number, ch: number) => {
      const aspect = cw / Math.max(ch, 1);
      camera.aspect = aspect;
      camera.position.z = aspect < 1.25 ? 7.6 * (1.25 / Math.max(aspect, 0.82)) : 7.6;
      camera.updateProjectionMatrix();
      renderer.setSize(cw, ch, false);
    };
    fitCamera(w, h);

    const ro = new ResizeObserver(() => {
      const nw = wrap.clientWidth || 480;
      const nh = wrap.clientHeight || 360;
      fitCamera(nw, nh);
      renderer.render(scene, camera);
    });
    ro.observe(wrap);

    return () => {
      renderer.setAnimationLoop(null);
      document.removeEventListener("visibilitychange", onVis);
      window.removeEventListener("pointermove", onMove);
      io.disconnect();
      ro.disconnect();
      mixer.stopAllAction();
      renderer.dispose();
    };
  }, []);

  return (
    <div ref={wrapRef} className="scene-stage" aria-label="3D concentric quota dial rings representing 5h, 7d, and Pool telemetry windows">
      {failed ? (
        <div className="scene-fallback"><p>3D preview unavailable in this browser context.</p></div>
      ) : (
        <canvas ref={canvasRef} className="scene-canvas" />
      )}
      <div className="scene-controls">
        <span className="scene-legend tabular-nums">5h / 7d / Pool dials</span>
        <button type="button" className="scene-toggle-btn" data-scene-toggle aria-pressed={paused} onClick={() => setPaused((p) => !p)}>
          {paused ? <PlayIcon size={14} /> : <PauseIcon size={14} />}
          <span>{paused ? "Play 3D scene" : "Pause 3D scene"}</span>
        </button>
      </div>
    </div>
  );
}
