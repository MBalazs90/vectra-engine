import { a6 as defineMiddleware, af as sequence } from './chunks/sequence_CwfXmTYq.mjs';
import 'piccolore';
import 'clsx';

const onRequest$1 = defineMiddleware(async (context, next) => {
  const { pathname } = context.url;
  return next();
});

const onRequest = sequence(
	
	onRequest$1
	
);

export { onRequest };
