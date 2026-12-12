# phase-retrieval

Recovers complex-valued signals from measurements that contain only magnitudes, as in coherent diffraction imaging, optics, crystallography and microscopy.

A detector records the intensity `|Ax|²` of a wave and loses its phase. Given the linear operator `A` and some knowledge about `x`, these algorithms find `x` again.

![The word PHASE, recovered from the intensity of its Fourier transform](https://raw.githubusercontent.com/sunsided/phase-retrieval/main/docs/found.png)

```rust
use num_complex::Complex;
use phase_retrieval::{Fourier2, InvalidMeasurement, Magnitudes, error_reduction, hybrid_input_output};

/// Finds an image of `nx` × `ny` samples from the intensity of its Fourier transform.
fn reconstruct(
    nx: usize,
    ny: usize,
    intensities: &[f64],
    support: &[bool],
    random_start: Vec<Complex<f64>>,
) -> Result<Vec<Complex<f64>>, InvalidMeasurement> {
    let camera = Fourier2::new(nx, ny);
    let measured = Magnitudes::from_intensities(intensities)?;
    let mut estimate = random_start;

    for _ in 0..200 {
        hybrid_input_output(&camera, &measured, support, &mut estimate, 0.9, 20);
        error_reduction(&camera, &measured, support, &mut estimate, 1);
    }

    Ok(estimate)
}
```

## Who this is for

Use this crate if your detector records only intensities, but you need the phase or the object behind it:

- **Coherent diffraction imaging:** recover an isolated object from its far-field diffraction pattern, as with X-rays, electrons or lasers, where no lens is available.
- **Transparent samples:** measure the phase delay of cells, glass or other clear objects from two pictures at different distances.
- **Beam and wavefront analysis:** find the wavefront of a laser beam from two pictures at different distances, without a wavefront sensor. A beam and its focus are a harder pair: in our simulations the search often got stuck.
- **Hologram design:** compute the phase pattern that turns a given beam into a wanted image. Gerchberg-Saxton was made for such pairs of intensities.
- **Research and teaching:** compare algorithms on your own measurement model through the `Operator` trait, or watch them converge in the viewer.

You need coherent light and some knowledge about the object: its outline, or a second intensity picture. Behaviour with noisy data is not tested yet, so check the results on simulations of your setup first. Ptychography and other methods that combine many overlapping pictures are not included.

## Examples

Run them in a clone of the [repository](https://github.com/sunsided/phase-retrieval), with `task run` or with `cargo run --release --example <name>`. They print to the terminal.

| Example | Shows |
|---|---|
| `recover_object` | an object, found from the intensity of its Fourier transform |
| `two_planes` | a transparent object, made visible with two pictures, and how to plug in another library as the operator |

| `recover_object` | `two_planes` |
|---|---|
| ![Output of recover_object](https://raw.githubusercontent.com/sunsided/phase-retrieval/main/docs/recover_object.png) | ![Output of two_planes](https://raw.githubusercontent.com/sunsided/phase-retrieval/main/docs/two_planes.png) |

The examples and tests need a clone of [wave-optics](https://github.com/sunsided/wave-optics) next to this one.

## Viewer

**[Try it in the browser](https://sunsided.github.io/phase-retrieval/)**, or run `task run:viewer`. It opens a window that shows the algorithms at work: the recording, the current estimate and the progress. It is a separate package in `viewer/`, needs Rust 1.95 and is not part of the published crate.

![A search after a few iterations](https://raw.githubusercontent.com/sunsided/phase-retrieval/main/docs/searching.png)

## Choosing the support

Success depends on the object. In the simulations for the viewer, a triangle with a side of 40 of 128 pixels was found from every start, one with a side of 58 pixels mostly not. Rectangular supports with Fourier magnitudes failed in all trials. Try several starts, and keep the result with the smallest `residual`.

## Algorithms

| Algorithm | Needs | Operator |
|---|---|---|
| Gerchberg-Saxton | magnitudes of `x` and of `Ax` | isometry |
| Error reduction | magnitudes of `Ax`, the support of `x` | isometry |
| Hybrid input-output (HIO) | magnitudes of `Ax`, the support of `x` | isometry |

`Fourier2` is a unitary two-dimensional Fourier transform. Any other measurement plugs in through the `Operator` trait, or as two closures with `FnOperator`: for example wave propagation over a distance, or Fourier transforms behind several masks.

Magnitudes never determine the global phase. Fourier magnitudes also stay the same when the signal is shifted, or mirrored and conjugated. `distance` and `distance_up_to_symmetry` compare results with a known signal and ignore these ambiguities.

## Tests

All tests use simulated data without noise and with known ground truth:

- HIO with error reduction recovers random complex objects from Fourier magnitudes and a triangular support.
- The same algorithms recover an object from one simulated Fresnel diffraction pattern.

Behaviour with noisy data is not tested yet.

## References

- R. W. Gerchberg and W. O. Saxton, "A practical algorithm for the determination of phase from image and diffraction plane pictures", Optik 35, 1972
- J. R. Fienup, "Phase retrieval algorithms: a comparison", 1982, [doi:10.1364/AO.21.002758](https://doi.org/10.1364/AO.21.002758)
- S. Marchesini, "A unified evaluation of iterative projection algorithms for phase retrieval", 2007, [doi:10.1063/1.2403783](https://doi.org/10.1063/1.2403783)

## Patents

`PATENTS.md` documents the patent screening of every method and what is excluded because of it.

## License

Licensed under any of EUPL-1.2, MIT or Apache-2.0, at your option. The texts are in `LICENSE-EUPL`, `LICENSE-MIT` and `LICENSE-APACHE`.
