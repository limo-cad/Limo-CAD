# Which wheel would you put on the cart?

Try [the paper puzzle](../../../assets/annie/learning/tutor/cart.md#half-the-tread-half-the-plastic) first. Each row contains **one editable design** and its export in millimeters. Open the .limo in Limo CAD. Choose Save As for changes. The 3MF is a mesh for inspection in a slicer. These small parts need adult handling.

## One hole, two treads

The axle is 6 mm across. Our trial bore is 6.3 mm across. The wheel must fit within an 18 mm circle, with 3 mm or more of wall on each side. The faces of the stops are 5.4 mm apart. We chose 0.4 mm total travel along the axle. Is that the same measurement as the space around the rod?

| Study | Design | Mesh | What to find |
|---|---|---|---|
| Full tread | [FullTread.limo](FullTread.limo) | [FullTread.3mf](FullTread.3mf) | Stand the wheel on edge in a side view. How far can the axle touch the hole? |
| Narrow tread with hub | [GuideHub.limo](GuideHub.limo) | [GuideHub.3mf](GuideHub.3mf) | Find the second extrusion in Design History. How can the road touch only 2.5 mm of tread while the axle still has 5 mm of guide? |
| A little extra wall | [MarginHub.limo](MarginHub.limo) | [MarginHub.3mf](MarginHub.3mf) | Try the 3.1 mm minimum. What stays the same as the first hub? |

**Check the file you will use.** If you require 3 mm on the mesh, the narrow tread study with a 3 mm nominal wall falls short. Its end wall measures 2.989 mm after export. The revised design gives 3.088 mm in its mesh. Keep the original 3 mm requirement on paper. Entering 3.1 mm changes the drawing. A customer asking for 3.1 mm in the file would still have to reject that mesh. Allow for actual print variation separately.

**Which uses less solid, and by how much?** Select each body and compare volumes in Measure. Check the [answer and the mesh comparison](../../../docs/agentic/annie-order-windows.md). If the customer wants the cart to bridge a groove in a rail, what other dimension do you need?

## When two promises collide

Start over with 13 mm of outside space, 3.5 mm minimum wall and 4.4 mm between stops. Draw a line through the center. Mark one wall, the hole, then the other wall. Which promise would you ask to change?

| Study | Design | Mesh | What the customer must accept |
|---|---|---|---|
| Keep the axle | [RaiseLimit.limo](RaiseLimit.limo) | [RaiseLimit.3mf](RaiseLimit.3mf) | The wheel is 13.3 mm across. Find the change in height of its center. |
| Keep the limit | [ChangeAxle.limo](ChangeAxle.limo) | [ChangeAxle.3mf](ChangeAxle.3mf) | The hole is 6 mm. A 5.7 mm rod gives the trial clearance. Recheck the frame and stops. |

## Make a new comparison

Use **Help → Annie’s workshop**. Open C1 or C2 in a new design with Annie on. Finish the follow-up and choose **Wheel order**. Enter your own sizes. **Check order** lets you revise them. **Build in Creative** prepares measured alternatives. Open one from the top bar and go back to the coupon for the next. Keep the same order and swap from C1 to C2 for a larger axle. Which promises can you still keep?

The [original five-piece kit](../print/README.md) includes the pin, coupon, ladder, two other wheels and a printable test record. Record material, settings, orientation and the cooled parts’ actual behavior if a parent runs a trial. The original 6 mm gauge is too large for the clearance in the **Change axle** study. Never force it through. No physical result is claimed here.
