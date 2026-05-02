// GSAP + Lenis + ScrollTrigger Animation Module
// Animations are driven by data-* attributes on HTML elements.

document.addEventListener('DOMContentLoaded', () => {
  // Initialize Lenis smooth scroll
  const lenis = new Lenis({
    duration: 1.2,
    easing: (t) => Math.min(1, 1.001 - Math.pow(2, -10 * t)),
    smoothWheel: true,
  });

  // Sync Lenis with GSAP ScrollTrigger
  lenis.on('scroll', ScrollTrigger.update);
  gsap.ticker.add((time) => {
    lenis.raf(time * 1000);
  });
  gsap.ticker.lagSmoothing(0);

  // === SCROLL ANIMATIONS ===

  // 1. Fade-in-up for any element with data-animate="fade-up"
  gsap.utils.toArray('[data-animate="fade-up"]').forEach((el) => {
    gsap.from(el, {
      y: 40,
      opacity: 0,
      duration: 0.8,
      ease: 'power2.out',
      scrollTrigger: {
        trigger: el,
        start: 'top 85%',
        once: true,
      },
    });
  });

  // 2. Stagger animation for card grids (data-animate="stagger-children")
  gsap.utils.toArray('[data-animate="stagger-children"]').forEach((container) => {
    const children = container.children;
    gsap.from(children, {
      y: 30,
      opacity: 0,
      duration: 0.6,
      stagger: 0.1,
      ease: 'power2.out',
      scrollTrigger: {
        trigger: container,
        start: 'top 80%',
        once: true,
      },
    });
  });

  // 3. Scale-in for hero images (data-animate="scale-in")
  gsap.utils.toArray('[data-animate="scale-in"]').forEach((el) => {
    gsap.from(el, {
      scale: 1.1,
      opacity: 0,
      duration: 1.2,
      ease: 'power3.out',
      scrollTrigger: {
        trigger: el,
        start: 'top 90%',
        once: true,
      },
    });
  });

  // 4. Parallax effect for background images (data-animate="parallax")
  gsap.utils.toArray('[data-animate="parallax"]').forEach((el) => {
    gsap.to(el, {
      yPercent: -20,
      ease: 'none',
      scrollTrigger: {
        trigger: el,
        start: 'top bottom',
        end: 'bottom top',
        scrub: 1,
      },
    });
  });

  // 5. Horizontal slide-in (data-animate="slide-left" / "slide-right")
  gsap.utils.toArray('[data-animate="slide-left"]').forEach((el) => {
    gsap.from(el, {
      x: -60,
      opacity: 0,
      duration: 0.8,
      ease: 'power2.out',
      scrollTrigger: {
        trigger: el,
        start: 'top 85%',
        once: true,
      },
    });
  });

  gsap.utils.toArray('[data-animate="slide-right"]').forEach((el) => {
    gsap.from(el, {
      x: 60,
      opacity: 0,
      duration: 0.8,
      ease: 'power2.out',
      scrollTrigger: {
        trigger: el,
        start: 'top 85%',
        once: true,
      },
    });
  });

  // 6. Text reveal - split heading text into spans and animate each (data-animate="text-reveal")
  gsap.utils.toArray('[data-animate="text-reveal"]').forEach((el) => {
    const text = el.textContent;
    el.innerHTML = text.split('').map((char) =>
      char === ' ' ? ' ' : `<span class="inline-block">${char}</span>`
    ).join('');
    gsap.from(el.children, {
      y: 20,
      opacity: 0,
      duration: 0.5,
      stagger: 0.02,
      ease: 'power2.out',
      scrollTrigger: {
        trigger: el,
        start: 'top 85%',
        once: true,
      },
    });
  });

  // 7. Counter animation for numbers (data-animate="counter" data-target="42891")
  gsap.utils.toArray('[data-animate="counter"]').forEach((el) => {
    const target = parseInt(el.dataset.target, 10);
    const obj = { val: 0 };
    gsap.to(obj, {
      val: target,
      duration: 2,
      ease: 'power1.out',
      scrollTrigger: {
        trigger: el,
        start: 'top 85%',
        once: true,
      },
      onUpdate: () => {
        el.textContent = Math.floor(obj.val).toLocaleString();
      },
    });
  });

  // 8. Navbar hide/show on scroll
  const nav = document.querySelector('nav');
  if (nav) {
    ScrollTrigger.create({
      start: 'top -80',
      end: 99999,
      onUpdate: (self) => {
        const direction = self.direction;
        if (direction === 1 && self.scroll() > 200) {
          nav.style.transform = 'translateY(-100%)';
          nav.style.transition = 'transform 0.3s ease';
        } else {
          nav.style.transform = 'translateY(0)';
        }
      },
    });
  }

  // Make lenis available globally for navigation
  window.lenis = lenis;
});
