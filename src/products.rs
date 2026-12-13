/// Main program file of each supported Adobe app (compared ignoring case).
/// If a folder has several of these, the one listed first is used.
///
/// Shared Adobe components, such as licensing, sign-in and update services,
/// are deliberately not listed.
pub const MAIN_PROGRAMS: &[&str] = &[
    // Creative Cloud apps
    "Acrobat.exe",
    "AcroRd32.exe",
    "Adobe Audition.exe",
    "Adobe Bridge.exe",
    "Adobe Media Encoder.exe",
    "Adobe Premiere Pro.exe",
    "Adobe Premiere.exe",
    "Adobe Premiere Rush.exe",
    "AfterFX.exe",
    "Animate.exe",
    "Character Animator.exe",
    "Dimension.exe",
    "Dreamweaver.exe",
    "Illustrator.exe",
    "InCopy.exe",
    "InDesign.exe",
    "Lightroom.exe",
    "Photoshop.exe",
    // Substance 3D
    "Adobe Substance 3D Designer.exe",
    "Adobe Substance 3D Modeler.exe",
    "Adobe Substance 3D Painter.exe",
    "Adobe Substance 3D Sampler.exe",
    "Adobe Substance 3D Stager.exe",
    // Elements
    "PhotoshopElementsEditor.exe",
    "PhotoshopElementsOrganizer.exe",
    "PremiereElementsEditor.exe",
    "Adobe Premiere Elements.exe",
    // Publishing and e-learning
    "Adobe Captivate.exe",
    "Adobe DNG Converter.exe",
    "DigitalEditions.exe",
    "FrameMaker.exe",
    "RoboHelp.exe",
    // Discontinued apps
    "Adobe Encore.exe",
    "Adobe Muse.exe",
    "Adobe Prelude.exe",
    "Fireworks.exe",
    "Flash.exe",
    "FlashBuilder.exe",
    "SpeedGrade.exe",
];
