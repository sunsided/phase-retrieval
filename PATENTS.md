# Patent screening

Last review: 2026-12-12. This is an engineering screening, not legal advice and not a freedom-to-operate analysis. The licenses of this crate grant no rights to third-party patents.

## Status values

| Status | Meaning |
|---|---|
| Classical | Established method published before 2000. Preliminary screening required |
| Review required | More recent method. Targeted patent screening required before publication |
| Screened | Documented searches, relevant claims assessed, no blocking claims identified |
| On hold | Potentially applicable claims identified or unresolved |

No status means "patent-free". Nobody can guarantee that.

## Methods in this crate

| Method | Published | Status | Estimated exposure |
|---|---|---|---|
| Gerchberg-Saxton | 1972 | Classical, preliminary screening | Low |
| Error reduction, hybrid input-output | 1978 to 1982 | Classical, preliminary screening | Low |

The classical methods were published decades ago, so a patent on the methods themselves would have expired or lack novelty. Newer patents can still cover specific combinations and devices that use them.

## Excluded

| Method | Status | Reason |
|---|---|---|
| Wirtinger Flow (2014, [arXiv:1407.1065](https://arxiv.org/abs/1407.1065)) | **Review required** | No patent on the method found, but no documented database search either. Two patents below claim applications of it. A patent filed at publication would run until about 2034 or 2035; this is a hypothetical horizon |
| Fourier ptychography | **On hold**, patent review required | US12237094B2 and EP2915180B1, see below. This includes examples and dedicated helpers |

Excluded methods are not in the published code, not even behind a Cargo feature, because a feature flag would still publish them.

## Scope limits

The crate offers generic solvers for magnitude measurements of any linear operator. It contains no acquisition hardware model, no radar processing, no hologram computation and no complete imaging system.

## Patents looked at

Data from Google Patents on 2026-12-12. Its status and expiry dates are estimates. The independent claims of US11137719B2 were read, and the first claim of the others.

| Patent | Owner | Estimated expiry | Relation |
|---|---|---|---|
| [US12237094B2](https://patents.google.com/patent/US12237094B2/en) | California Institute of Technology | 2033-10-28 | Claim 1 covers the Fourier ptychography reconstruction itself: for each illumination angle, transform a region of Fourier space, replace the amplitude with the measured one, transform back and update the region. It is not limited to microscope hardware |
| [EP2915180B1](https://patents.google.com/patent/EP2915180B1/en) | California Institute of Technology | 2033-10-28 | Same priority. Claim 1 covers an imaging device: illuminator, lens, detector and a processor that runs the iterative reconstruction |
| [US11137719B2](https://patents.google.com/patent/US11137719B2/en) | University of North Carolina at Chapel Hill | 2039-12-11 | Claim 1 covers computing a hologram by optimization with Wirtinger derivatives of an amplitude error, and showing it on a spatial light modulator. The mathematics is close to gradient-based phase retrieval; the claim is about displaying holograms. Claim 27 covers software on a storage medium for the same steps. All three independent claims (1, 14, 27) include configuring and illuminating a spatial light modulator |
| [US12566260B2](https://patents.google.com/patent/US12566260B2/en) | Tata Consultancy Services | 2044-10-11 | Describes regularized Wirtinger Flow. It names Wirtinger Flow in its claims. Claim 1 covers passive synthetic aperture radar: receiving the radar signals, autocorrelating them, and solving for the reflectivities with an augmented Lagrangian |

Combining this crate with a hologram display or with phaseless passive radar leads into the field of the last two patents.

## Searches

- Done: two web searches, for Wirtinger Flow with its authors and for its claim terms. No patent on the method was found.
- Second-hand: an external search report from 2026-12-12 says that Espacenet, the EPO register, the USPTO, Patentscope and J-PlatPat were searched by inventor, applicant and keyword, without finding a patent on any method listed here. It contains no queries or hit lists, and some of its claim descriptions were wrong when checked against the patents. It therefore supports the statuses here but does not justify "Screened".
- Not done: a documented search in Espacenet, DPMAregister and the USPTO search, by inventor (Candès, Li, Soltanolkotabi), applicant (Stanford University) and synonyms such as "quadratic measurements" and "spectral initialization".
