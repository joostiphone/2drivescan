@extends('layouts.app')

@section('title', __('site.changelog.title').' — 2DriveScan')

@section('content')
    <section class="page-hero">
        <div class="container">
            <h1>{{ __('site.changelog.title') }}</h1>
            <p class="lead">{{ __('site.changelog.lead') }}</p>
        </div>
    </section>

    <section class="section section-tight">
        <div class="container narrow">
            @php($latest = collect($entries)->search(fn ($e) => ! $e['unreleased']))
            @forelse ($entries as $i => $entry)
                <article class="release reveal" id="{{ $entry['unreleased'] ? 'unreleased' : 'v'.$entry['version'] }}">
                    <header>
                        <h2>{{ $entry['unreleased'] ? __('site.changelog.unreleased') : 'v'.$entry['version'] }}</h2>
                        @if ($i === $latest)<em class="badge">{{ __('site.changelog.latest') }}</em>@endif
                        @if ($entry['date'])
                            <time datetime="{{ $entry['date'] }}">{{ \Illuminate\Support\Carbon::parse($entry['date'])->locale(app()->getLocale())->isoFormat('D MMMM YYYY') }}</time>
                        @endif
                    </header>
                    <div class="prose">{!! $entry['html'] !!}</div>
                </article>
            @empty
                <p class="empty">{{ __('site.changelog.empty') }}</p>
            @endforelse
        </div>
    </section>
@endsection
