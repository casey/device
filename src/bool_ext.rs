pub(crate) trait BoolExt {
  fn into_f32(self) -> f32;
}

impl BoolExt for bool {
  fn into_f32(self) -> f32 {
    u8::from(self) as f32
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn into_f32() {
    assert_eq!(false.into_f32(), 0.0);
    assert_eq!(true.into_f32(), 1.0);
  }
}
