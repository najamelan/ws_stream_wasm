wasm_bindgen_test_configure!( run_in_browser );



// What's tested:
//
// ✔ A failed connection doesn't log the warning for a connect future that was dropped.
//
// In its own file, because a test binary can only set one logger.
//
use
{
	log               :: { Level, LevelFilter, Log, Metadata, Record } ,
	std::sync         :: { Mutex                                     } ,
	wasm_bindgen_test :: { *                                         } ,
	ws_stream_wasm    :: { *                                         } ,
};


// Keeps the warnings and errors that are logged.
//
struct Capture
{
	logged: Mutex< Vec<String> >,
}



impl Log for Capture
{
	fn enabled( &self, metadata: &Metadata<'_> ) -> bool
	{
		metadata.level() <= Level::Warn
	}


	fn log( &self, record: &Record<'_> )
	{
		if self.enabled( record.metadata() )
		{
			self.logged.lock().expect( "lock" ).push( record.args().to_string() );
		}
	}


	fn flush( &self ) {}
}


static CAPTURE: Capture = Capture { logged: Mutex::new( Vec::new() ) };


#[ wasm_bindgen_test ]
//
async fn connect_failed_no_warning()
{
	log::set_logger( &CAPTURE ).expect( "set logger" );

	log::set_max_level( LevelFilter::Warn );

	let res = WsMeta::connect( "ws://127.0.0.1:33212/", None ).await;

	assert!( matches!(res, Err(WsErr::ConnectionFailed { .. })), "{res:?}" );

	assert_eq!( *CAPTURE.logged.lock().expect("lock"), Vec::<String>::new() );
}
