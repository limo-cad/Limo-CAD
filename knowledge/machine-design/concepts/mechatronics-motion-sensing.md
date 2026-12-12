---
type: Concept
title: Motion, sensing and control in a machine
description: Give a mechanism a job and trace how an actuator, a sensor and a controller carry it out.
status: draft
sources: mit-2007
topics: mechatronics, machine-elements, mechanisms, teaching, simulation
keywords: motor, actuator, sensor, encoder, switches, feedback loop, control, drive, wiring, load, stroke, robot, repeatability
related_recipes: d-screw-vise, vertical-axis-turbine
---

# Motion, sensing and control in a machine

Imagine a small model lift. A motor turns a screw. The screw moves the lift bed. A switch at the top tells the controller when the bed arrives. The motor supplies motion, the mechanism directs it, the sensor reports what happened, and the controller decides when to start and stop.

| Part of the system | Question to answer in CAD |
| --- | --- |
| Mechanism | Where is each pivot, guide or travel axis? |
| Actuator | Where does it mount, and what does its output connect to? |
| Sensor | What moves past it, and where does it detect that movement? |
| Cable | Where can it bend and travel without touching moving parts? |
| Controller | What should the machine do when the sensor says it has arrived? |

For a CAD exercise, block out a platform and guide with simple shapes. Draw the lowest and highest positions of the platform. Add a shape for the switch and a line for the cable. Inspect both endpoints and one intermediate position. See whether the platform reaches the switch and whether anything else hits it first.

A position sensor gives a controller information it can use to correct motion. A simple switch only says whether the mechanism reached one position. An encoder can report motion over a range. First model what each sensor needs to see or touch. Use the selected part's documentation for mounting dimensions, sensing distance and cable bend requirements.

An assembly pose can check layout and interference. Check the [simulation guide](simulation-verification.md) before treating a predicted result as a measurement. For an exercise with physical equipment, let an adult handle power and the moving test hardware.

[MIT Design and Manufacturing I syllabus](https://ocw.mit.edu/courses/2-007-design-and-manufacturing-i-spring-2009/pages/syllabus/)
