# A wheel order on Windows

[Try the lesson](../../assets/annie/learning/tutor/cart.md#half-the-tread-half-the-plastic) · [Open the five designs and 3MF exports](../../examples/annie/wheel-orders/README.md) · [Review the dialogue](../../assets/annie/learning/wheel-order.json) · [Review the CAD checks](../../desktop/src/session_bridge/native_interface/controller/annie_order.rs)

Windows release from `e0f3d763c7671a1f6d11d913abaad5d467458434`, x86_64-pc-windows-msvc, native computer control enabled. SHA-256 of limo-cad.exe was `d441cc6a45ffa65d83157c37e2768594ff72417d60f1159acc76d936910a7a8e`. The later changes are teaching material, examples, evidence and tests. The [Rust driver](../../desktop/tests/annie_stage.rs) controlled private copies through the application’s native interface and CAD tools, starting with Annie disabled. No user tabs, installed files, cloud requests or printer commands were involved.

## The decision

On the **completed** C1 coupon I asked Annie to use my 6.3 mm bore. She [rejected a 1 mm stop spacing](../qualification/annie/orders/short-stops.png) and retained the other two fields. I [corrected the spacing](../qualification/annie/orders/order.png). With a 5.4 mm distance and 0.4 mm total end travel, she [asked for a prediction](../qualification/annie/orders/predict-volume.png). Does half the tread save half the solid?

| Customer | Bore | Outside | Hub diameter | Full tread volume | Stepped volume | Saved |
|---|---:|---:|---:|---:|---:|---:|
| C1, 3 mm rim | 6.3 | 18 | 12.3 | [1116.48](../qualification/annie/orders/FullTread.png) | [777.37](../qualification/annie/orders/GuideHub.png) | 30.4% |
| C2, 3 mm rim | 8.3 | 18 | 14.3 | 1001.81 | [767.16](../qualification/annie/orders/larger-axle.png) | 23.4% |
| C1, 3.1 mm rim | 6.3 | 18 | 12.5 | 1116.48 | [787.11](../qualification/annie/orders/MarginHub.png) | 29.5% |

Lengths in mm and volumes in mm³. The stepped designs retain the 5 mm guide. The second extrusion joins the hub to the 2.5 mm tread. A centered Hole finishes the body. For each idea, the code checks one rebuilt solid, both ends of each cylindrical section, the visible instance in Measure and its volume against the sum of the annular sections. The figures describe CAD solid volume. Filament use, wear, grip and actual fit remain open.

## The thinnest place

I expected the 3 mm hub wall to pass a 3 mm minimum in the file for the slicer. **It missed.** The [Rust export test](../../crates/export/tests/annie_workshop.rs) reads the actual triangles, checks units, component placement, closed directed edge pairs, topology and openings, and sums signed volume. At the end of the guide it measures vertex-to-segment distances in both directions between the nested polygons. It does not assume the two polygons line up.

| File | Mesh volume in mm³ | Inscribed bore in mm | Thinnest end wall in mm |
|---|---:|---:|---:|
| FullTread | 1110.823 | 6.2760 | No step |
| GuideHub | 773.427 | 6.2760 | 2.988584 |
| MarginHub | 783.116 | 6.2760 | 3.088204 |

**Revision.** Changing Extrude1 to 3.5 mm [moved the shoulder](../qualification/annie/orders/revised.png) but left the end diameters alone. Changing the order to 18, 3.1 and 5.4 enlarged the hub. Its mesh clears the original 3 mm target for about 9.74 mm³ extra CAD volume. Neither result predicts the minimum in a physical print. The lesson now asks the learner to test both changes. Annie reports CAD volumes in the application. The polygon comparison is a separate exercise with the published files.

## When the brief cannot be met

For C1 I tried [13, 3.5 and 4.4](../qualification/annie/orders/two-promises.png). The wheel needs 13.3 mm to keep its bore. A second design keeps the limit by changing the bore to 6 and the trial axle to 5.7. A private Rust variation repeated the job on C2 with 15, 3.5 and 6.4. Its two wheels measured 15.3 × 6 with an 8.3 hole and 15 × 6 with an 8 hole. The latter needs a 7.7 mm axle for the chosen gap. The customer still has to agree to change a promise.

- Returned to the same coupon and checked the live model and saved bytes after each design. With an unopened idea available, changed the C1 hole to 6.5. The job returned to correction and the old offer disappeared. Saved separately. The C2 variation also returned to correction at 8.5.
- Reopened private copies of all five published designs. Edited Extrude1, rebuilt, checked the circles at both ends of the bore and tread and at both ends of each hub, then saved under new names. Both guides remained 5 mm long. Each flat wheel changed total width. All source files and practice copies matched the originals byte for byte.
- **First failure.** At d572a71a the native window offered no ideas and two library tests returned “Choose a visible component occurrence”. Measure needed the occurrence associated with the body. Supplying the visible pose from the same frame fixed both tests and the original order. This was an application defect. PowerShell’s warning about an unused bevy_image patch was present on successful Cargo runs too.

## Checks

The Windows release library passed 1,283 tests with 24 ignored. Strict Clippy passed for all desktop targets and features and the workshop export test. Both export tests passed. Explicit private native runs passed for the history demonstration and eleven guided jobs together (256.64 s), the extended C1 study (53.32 s), C2 variation (37.40 s) and five reopen-and-edit checks (16.58 s). The course includes incorrect predictions and edits, rejection, local questions, separate Creative designs, both ladder depths and the slider reaching contact at 0.80 s. See the [earlier course record](annie-selection-windows.md) for the selection and gaze study.

To repeat, use the [Windows setup and commands](annie-character.md#reproduce-on-windows) with the current trial file. The C2 variation used the second sheet and the values above. For the meshes run `cargo test -p limo-cad-export --test annie_workshop -- --nocapture` in the registered lane. Parent-supervised printing and the [two learner rounds and follow-up](annie-workshop.md#supervised-rounds) remain unscheduled. No child outcome is inferred from these tests.
