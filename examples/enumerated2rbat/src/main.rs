use std::fs::File;
use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use io::BufReader;
use io::Read;

use rs_enumerated2rbat::arrow;

use arrow::array::Array;
use arrow::array::Int32Builder;

use arrow::record_batch::RecordBatch;

use arrow::datatypes::DataType;
use arrow::datatypes::Schema;

use rs_enumerated2rbat::generic::enumerated2batch_serial;
use rs_enumerated2rbat::primitive::names2schema_serial;

fn raw2integers<R>(rdr: R) -> impl Iterator<Item = Result<i32, io::Error>>
where
    R: Read,
{
    let mut br = BufReader::new(rdr);
    let mut buf: [u8; 4] = [0; 4];
    std::iter::from_fn(move || match br.read_exact(&mut buf) {
        Ok(()) => Some(Ok(i32::from_le_bytes(buf))),
        Err(ref e) if e.kind() == io::ErrorKind::UnexpectedEof => None,
        Err(e) => Some(Err(e)),
    })
}

fn integers2array<I>(ints: I) -> Result<Arc<dyn Array>, io::Error>
where
    I: Iterator<Item = Result<i32, io::Error>>,
{
    let mut builder = Int32Builder::new();

    for value in ints {
        let v = value?;
        builder.append_value(v);
    }

    Ok(Arc::new(builder.finish()))
}

fn schema() -> Schema {
    names2schema_serial("serial", "value", DataType::Int32)
}

fn filename2integers<P>(
    filename: P,
) -> Result<impl Iterator<Item = Result<i32, io::Error>>, io::Error>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(raw2integers(file))
}

fn env2filename() -> Result<String, io::Error> {
    std::env::var("RAW_INTEGERS_LE").map_err(io::Error::other)
}

fn env2array() -> Result<Arc<dyn Array>, io::Error> {
    let filename = env2filename()?;
    let ints = filename2integers(Path::new(&filename))?;
    integers2array(ints)
}

fn values2batch(sch: Schema, vals: Arc<dyn Array>) -> Result<RecordBatch, io::Error> {
    enumerated2batch_serial(Arc::new(sch), vals)
}

fn env2batch() -> Result<RecordBatch, io::Error> {
    let array = env2array()?;
    let schema = schema();
    values2batch(schema, array)
}

fn print_batch(b: &RecordBatch) -> Result<(), io::Error> {
    println!("{b:#?}");
    Ok(())
}

fn sub() -> Result<(), io::Error> {
    let batch = env2batch()?;
    print_batch(&batch)?;
    Ok(())
}

fn main() -> ExitCode {
    match sub() {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
