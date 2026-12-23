use cairo::{Format, ImageSurface};
use snipdraft::app::dispatch_capture;
use snipdraft::capture::{CaptureError, CaptureOrigin, CapturePort, CaptureResult};
use snipdraft::error::AppError;

struct FakePort {
    outcome: FakeOutcome,
}

enum FakeOutcome {
    Cancelled,
    Success,
}

impl CapturePort for FakePort {
    fn capture_region(&self) -> Result<CaptureResult, CaptureError> {
        match self.outcome {
            FakeOutcome::Cancelled => Err(CaptureError::Cancelled),
            FakeOutcome::Success => Ok(CaptureResult {
                surface: ImageSurface::create(Format::ARgb32, 1, 1).unwrap(),
                origin: CaptureOrigin::X11Selection,
            }),
        }
    }
}

#[test]
fn portal_cancellation_does_not_auto_save() {
    let port = FakePort {
        outcome: FakeOutcome::Cancelled,
    };
    let mut saves = 0;
    let result = dispatch_capture(&port, |_| {
        saves += 1;
        Ok(())
    });
    assert!(matches!(result, Err(AppError::Cancelled)));
    assert_eq!(saves, 0);
}

#[test]
fn successful_capture_reaches_auto_save_boundary_once() {
    let port = FakePort {
        outcome: FakeOutcome::Success,
    };
    let mut saves = 0;
    let result = dispatch_capture(&port, |_| {
        saves += 1;
        Ok(())
    });
    assert!(result.is_ok());
    assert_eq!(saves, 1);
}
