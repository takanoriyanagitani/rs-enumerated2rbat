use std::io;
use std::sync::Arc;

use arrow::array::Int32Array;
use arrow::array::Int64Array;

use arrow::array::Array;

use arrow::datatypes::SchemaRef;

use arrow::record_batch::RecordBatch;

pub fn enumerated2batch_bigserial(
    sch: SchemaRef,
    values: Arc<dyn Array>,
) -> Result<RecordBatch, io::Error> {
    let sz: usize = values.len();
    let si: i64 = sz as i64;
    let it = 0i64..si;
    let ia = Int64Array::from_iter_values(it);
    RecordBatch::try_new(sch, vec![Arc::new(ia), values]).map_err(io::Error::other)
}

pub fn enumerated2batch_serial(
    sch: SchemaRef,
    values: Arc<dyn Array>,
) -> Result<RecordBatch, io::Error> {
    let sz: usize = values.len();
    let si: i32 = sz as i32;
    let it = 0i32..si;
    let ia = Int32Array::from_iter_values(it);

    RecordBatch::try_new(sch, vec![Arc::new(ia), values]).map_err(io::Error::other)
}
