## #56 - A general tolerance that is not on the drawing

**PROPOSED, not decided.** Until it is, the page does what is recommended here in the first point: it assumes nothing.

A general tolerance on the drawing is read and said at each size without one of its own ([how](../reading.md#the-general-tolerance)). The question is only what the page does when none stands there.

**Recommendation**

- **No silent default.** The page says "The page found no general tolerance on the drawing. None is assumed." and offers some with one press. None is marked as chosen before.
- **What is offered:**

| Drawing in | For | Offered | Why this one |
|---|---|---|---|
| mm | machined | ISO 2768-m, also -f and -c | the standard is for parts made by metal removal or from sheet metal [1]; one university workshop marks class m as usual with it [2] |
| mm | welded | ISO 13920-B | the standard is for welded structures [3]. B is the class of its own example, no recommendation of it |
| inch | machined | `.XX ±.01`, `.XXX ±.005` | the sample title block of a machine shop [4]. For `.XXX` a catalogue says the same, for `.XX` it says ±.020 [5] |
| inch | welded | nothing | no source was found; the person types it |

- **What is chosen is called ASSUMED** at each size, above the button that saves, in the file (`from: "assumed"`) and in the plugin. It never becomes "from the drawing", never changes a size, and goes away when the unit is changed.
- **The values of the two standards** for lengths are in the page (`web/page/iso-tolerances.js`), so that a size can say its limits. Taking these numbers is a part of this decision: the edition read says that its details, such as sizes, may be used in putting the standard into practice [1]. No text of a standard is copied.

**Why no default.** The sources speak against one:

- ISO 2768-1 holds when the drawing or a document that belongs to it refers to it [1]. ISO 13920 says that the tolerances are those stated in the drawing, and that documents without a reference to general tolerances are incomplete [3]. The fabrication tolerances of NASA's Johnson Space Center hold only where that document is named [6].
- The class depends on the shop and on how the part is made, and the drawing does not say that here.
- The sources for inches differ by a factor of two.

**Other ways**

- *ISO 2768-m and `.XX ±.01 .XXX ±.005` filled in, called assumed:* one press less. But it stands at every size of a drawing that says nothing, and a person who does not look takes it for a fact.
- *Nothing offered:* safest, but then each person looks up the same tables.

**What the page does not say.** ISO 2768-1 has a table of its own for external radii and chamfers, and both standards give angles by the length of the shorter side: there the page says that it has to be looked up. A number of decimals says little in millimeters, where whole numbers are written without decimals [4]; so nothing by decimals is offered there.

**Sources**, all read in December 2026:

1. ISO 2768-1:1989 as the Indian Standard [IS 2102 (Part 1):1993](https://law.resource.org/pub/in/bis/S01/is.2102.1.1993.pdf): scope on page 1, tables 1 to 3 on page 2, the note on its use on the page about copyright. A new edition of 2026 seems to exist and could not be read: a drawing that names ISO 2768 with a class means the table here only if it means the edition of 1989.
2. Technical University of Munich, workshop: [Allgemeintoleranzen nach DIN ISO 2768](https://www.epe.ed.tum.de/fileadmin/w00bzo/ewt/Werkstatt/Allgemeintoleranzen_nach_DIN_ISO_2768.pdf). Its coarse row differs from the standard for small sizes; the values here are those of the standard.
3. ISO 13920:2023, [preview of the publisher](https://cdn.standards.iteh.ai/samples/86032/6a10638b107840019760287ed21b44f1/ISO-13920-2023.pdf): scope on page 1, table 1 on page 2, the example on page 5.
4. GTRI Machine Services, [Drafting Standards](https://gtri.gatech.edu/pdfs/MSD_Drafting_Standards_for_GTRI_9_1_2011_updated_12_16.pdf), 2011: the title block on page 2, decimals and tolerances on page 6, the sample on page 8, millimeters on page 12.
5. Carr Lane, [General engineering information](https://www.carrlane.com/en-us/general-engineering-information).
6. NASA [JSC-67701](https://standards.nasa.gov/system/files/tmp/JSC-67701_JSC_Fabrication_Tolerances_and_Practices_Basic_DCN001_Final.pdf), 2025, page 8.

**The file** gets two optional fields within versions 1 and 2, as `key` and `unit_from` were added: `drawing.general_tolerance` and `role` of a dimension ([format](../format.md)). A drawing without one has no such field.

**Cost to change.** What is offered, and a default: small. The fields: other programs can depend on them.
