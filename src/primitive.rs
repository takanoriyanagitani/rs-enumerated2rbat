use std::io;
use std::sync::Arc;

use arrow::array::PrimitiveArray;

use arrow::datatypes::ArrowPrimitiveType;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;
use arrow::datatypes::SchemaRef;

use arrow::record_batch::RecordBatch;

pub fn primitive2enumerated_bigserial<V>(
    sch: SchemaRef,
    values: PrimitiveArray<V>,
) -> Result<RecordBatch, io::Error>
where
    V: ArrowPrimitiveType,
{
    let arr: Arc<dyn arrow::array::Array> = Arc::new(values);
    crate::generic::enumerated2batch_bigserial(sch, arr)
}

pub fn primitive2enumerated_serial<V>(
    sch: SchemaRef,
    values: PrimitiveArray<V>,
) -> Result<RecordBatch, io::Error>
where
    V: ArrowPrimitiveType,
{
    let arr: Arc<dyn arrow::array::Array> = Arc::new(values);
    crate::generic::enumerated2batch_serial(sch, arr)
}

pub fn names2schema_bigserial(ename: &str, vname: &str, dtyp: DataType) -> Schema {
    Schema::new(vec![
        Field::new(ename, DataType::Int64, false),
        Field::new(vname, dtyp, false),
    ])
}

pub fn names2schema_serial(ename: &str, vname: &str, dtyp: DataType) -> Schema {
    Schema::new(vec![
        Field::new(ename, DataType::Int32, false),
        Field::new(vname, dtyp, false),
    ])
}
