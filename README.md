# phase-retrieval

Recovers complex-valued signals from measurements that contain only magnitudes, as in coherent diffraction imaging, optics, crystallography and microscopy.

**Status:** placeholder release. It reserves the name and contains no code yet.

## Planned scope

- Gerchberg-Saxton for magnitudes known in two planes
- Error reduction and hybrid input-output (HIO) with a support constraint
- Wirtinger Flow with spectral initialization for general linear measurements
- Error metrics that ignore the ambiguities of the problem: global phase, translation, conjugate flip

## Later

- Relaxed averaged alternating reflections (RAAR)
- Truncated and amplitude-based flows
- Fourier ptychography

No neural networks and no model weights: results follow from an explicit measurement model.

## License

Licensed under any of EUPL-1.2, MIT or Apache-2.0, at your option. The texts are in `LICENSE-EUPL`, `LICENSE-MIT` and `LICENSE-APACHE`.
