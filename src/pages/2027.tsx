import {useEffect, useRef, useState, type ReactNode} from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import Translate, {translate} from '@docusaurus/Translate';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Heading from '@theme/Heading';
import Layout from '@theme/Layout';

import styles from './2027.module.css';

const source = 'https://github.com/frus-rs/frus-website/tree/master/greeting/src';
const NAME_MAX = 40;

// A name from an address: one line, no control or direction-changing characters, and not long.
const clean = (name: string) => [...name.replace(/[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/gu, '')].slice(0, NAME_MAX).join('');

// The card's font has these scripts. A name in another one shows in the page's title only,
// rather than as empty boxes in the sky.
const drawable = (name: string) =>
  /^[\p{Script=Latin}\p{Script=Greek}\p{Script=Cyrillic}\p{Mn}\p{Nd}\p{P}\p{Zs}]*$/u.test(name);

type Status = {kind: 'loading'; percent?: number} | {kind: 'ready'} | {kind: 'failed'};

export default function NewYear(): ReactNode {
  const frame = useRef<HTMLIFrameElement>(null);
  const [name, setName] = useState('');
  const [status, setStatus] = useState<Status>({kind: 'loading'});
  const [copied, setCopied] = useState(false);
  const [canShare, setCanShare] = useState(false);
  const app = useBaseUrl('/greeting-app/');
  const greeting = translate({id: 'newyear.greeting', message: 'Happy New Year'});
  const to = clean(name).trim();

  // Read after the first render: the page is built with no address to read.
  useEffect(() => {
    setName(clean(new URLSearchParams(location.search).get('to') ?? ''));
    setCanShare(typeof navigator.share === 'function');
  }, []);

  useEffect(() => {
    const listen = (event: MessageEvent) => {
      if (event.source !== frame.current?.contentWindow || event.origin !== location.origin) return;
      switch (event.data?.type) {
        case 'progress':
          setStatus({kind: 'loading', percent: event.data.percent});
          break;
        case 'ready':
        case 'failed':
          setStatus({kind: event.data.type});
          break;
        default:
      }
    };
    addEventListener('message', listen);
    // The frame may have spoken before this page was listening: ask it again.
    frame.current?.contentWindow?.postMessage({type: 'hello'}, location.origin);
    return () => removeEventListener('message', listen);
  }, []);

  useEffect(() => {
    if (status.kind !== 'ready') return;
    frame.current?.contentWindow?.postMessage(
      {type: 'card', greeting, name: drawable(to) ? to : ''},
      location.origin,
    );
  }, [status.kind, greeting, to]);

  const link = () => {
    const url = new URL(location.pathname, location.origin);
    if (to) url.searchParams.set('to', to);
    return url.href;
  };

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(link());
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      // No clipboard here: put the link where it can be copied by hand.
      history.replaceState(null, '', link());
    }
  };

  const share = () => {
    // Closing the share sheet rejects: nothing to say about it.
    navigator.share({title: `${greeting} 2027`, url: link()}).catch(() => undefined);
  };

  return (
    <Layout
      title={translate({id: 'newyear.meta.title', message: 'Happy New Year 2027'})}
      description={translate({
        id: 'newyear.meta.description',
        message: 'A New Year card with fireworks, drawn in your browser by frus. Write a name and share it.',
      })}>
      <main className={clsx('container', styles.page)}>
        <Heading as="h1" className={styles.title}>
          {greeting} <span className="frus-gradient-text">2027</span>
          {to && `, ${to}`}
        </Heading>

        <div className={styles.sky}>
          <iframe
            ref={frame}
            className={clsx(styles.frame, status.kind === 'ready' && styles.shown)}
            src={app}
            title={translate({id: 'newyear.frame', message: 'Fireworks over a night sky'})}
            sandbox="allow-scripts allow-same-origin"
          />
          {status.kind !== 'ready' && (
            <p className={styles.status} role="status">
              {status.kind === 'failed' ? (
                <Translate id="newyear.failed">The fireworks cannot be drawn in this browser. The wishes still count!</Translate>
              ) : (
                <>
                  <Translate id="newyear.loading">Lighting the fuses…</Translate>
                  {status.percent !== undefined && ` ${status.percent}%`}
                </>
              )}
            </p>
          )}
        </div>

        <form
          className={styles.form}
          onSubmit={(event) => {
            event.preventDefault();
            copy();
          }}>
          <label className={styles.field}>
            <span>
              <Translate id="newyear.name">Who is it for?</Translate>
            </span>
            <input
              value={name}
              maxLength={NAME_MAX}
              autoComplete="off"
              placeholder={translate({id: 'newyear.name.placeholder', message: 'A name'})}
              onChange={(event) => setName(event.target.value)}
            />
          </label>
          <button type="submit" className="button button--primary">
            <span aria-live="polite">
              {copied
                ? translate({id: 'newyear.copied', message: 'Link copied'})
                : translate({id: 'newyear.copy', message: 'Copy the card’s link'})}
            </span>
          </button>
          {canShare && (
            <button type="button" className="button button--secondary" onClick={share}>
              <Translate id="newyear.share">Share</Translate>
            </button>
          )}
        </form>

        <p className={styles.note}>
          <Translate id="newyear.about">
            Press the sky to add a firework. All of it is a small frus application, written in Rust and
            drawn on your GPU.
          </Translate>{' '}
          <Link href={source}>
            <Translate id="newyear.source">See the code</Translate>
          </Link>
          {' · '}
          <Link to="/docs/getting-started">
            <Translate id="newyear.start">Build your own</Translate>
          </Link>
        </p>
      </main>
    </Layout>
  );
}
