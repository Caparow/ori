import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Highlight, Highlight_JsonCodec, Highlight_UEBACodec} from './Highlight'
import {TaskRef, TaskRef_JsonCodec, TaskRef_UEBACodec} from './TaskRef'

export class SearchHit implements BaboonGeneratedLatest {
    private readonly _ancestors: Array<TaskRef> | undefined;
    private readonly _ancestorsOmitted: bigint | undefined;
    private readonly _source: string | undefined;
    private readonly _type: string;
    private readonly _field: string;
    private readonly _text: string;
    private readonly _hit: string;
    private readonly _line: bigint;
    private readonly _project: string | undefined;
    private readonly _task: string | undefined;
    private readonly _artifact: string | undefined;
    private readonly _truncated: boolean | undefined;
    private readonly _semanticOnly: boolean | undefined;
    private readonly _page: bigint | undefined;
    private readonly _taskId: string | undefined;
    private readonly _taskTitle: string | undefined;
    private readonly _taskStatus: string | undefined;
    private readonly _taskDisposition: string | undefined;
    private readonly _taskArchived: boolean | undefined;
    private readonly _taskType: string | undefined;
    private readonly _sourceId: bigint | undefined;
    private readonly _sourceKey: string | undefined;
    private readonly _sourceFamily: string | undefined;
    private readonly _sourceKind: string | undefined;
    private readonly _sourceLabel: string | undefined;
    private readonly _snippetTruncatedStart: boolean | undefined;
    private readonly _snippetTruncatedEnd: boolean | undefined;
    private readonly _label: string | undefined;
    private readonly _location: string | undefined;
    private readonly _revision: string | undefined;
    private readonly _digest: string | undefined;
    private readonly _snippet: string | undefined;
    private readonly _snippetStartByte: bigint | undefined;
    private readonly _startByte: bigint | undefined;
    private readonly _endByte: bigint | undefined;
    private readonly _score: number | undefined;
    private readonly _matchedBy: Array<string> | undefined;
    private readonly _highlights: Array<Highlight> | undefined;
    private readonly _flowState: string | undefined;
    private readonly _waitKey: string | undefined;

    constructor(ancestors: Array<TaskRef> | undefined, ancestorsOmitted: bigint | undefined, source: string | undefined, type_: string, field: string, text: string, hit: string, line: bigint, project: string | undefined, task: string | undefined, artifact: string | undefined, truncated: boolean | undefined, semanticOnly: boolean | undefined, page: bigint | undefined, taskId: string | undefined, taskTitle: string | undefined, taskStatus: string | undefined, taskDisposition: string | undefined, taskArchived: boolean | undefined, taskType: string | undefined, sourceId: bigint | undefined, sourceKey: string | undefined, sourceFamily: string | undefined, sourceKind: string | undefined, sourceLabel: string | undefined, snippetTruncatedStart: boolean | undefined, snippetTruncatedEnd: boolean | undefined, label: string | undefined, location: string | undefined, revision: string | undefined, digest: string | undefined, snippet: string | undefined, snippetStartByte: bigint | undefined, startByte: bigint | undefined, endByte: bigint | undefined, score: number | undefined, matchedBy: Array<string> | undefined, highlights: Array<Highlight> | undefined, flowState: string | undefined, waitKey: string | undefined) {
        this._ancestors = ancestors
        this._ancestorsOmitted = ancestorsOmitted
        this._source = source
        this._type = type_
        this._field = field
        this._text = text
        this._hit = hit
        this._line = line
        this._project = project
        this._task = task
        this._artifact = artifact
        this._truncated = truncated
        this._semanticOnly = semanticOnly
        this._page = page
        this._taskId = taskId
        this._taskTitle = taskTitle
        this._taskStatus = taskStatus
        this._taskDisposition = taskDisposition
        this._taskArchived = taskArchived
        this._taskType = taskType
        this._sourceId = sourceId
        this._sourceKey = sourceKey
        this._sourceFamily = sourceFamily
        this._sourceKind = sourceKind
        this._sourceLabel = sourceLabel
        this._snippetTruncatedStart = snippetTruncatedStart
        this._snippetTruncatedEnd = snippetTruncatedEnd
        this._label = label
        this._location = location
        this._revision = revision
        this._digest = digest
        this._snippet = snippet
        this._snippetStartByte = snippetStartByte
        this._startByte = startByte
        this._endByte = endByte
        this._score = score
        this._matchedBy = matchedBy
        this._highlights = highlights
        this._flowState = flowState
        this._waitKey = waitKey
    }

    public get ancestors(): Array<TaskRef> | undefined {
        return this._ancestors;
    }
    public get ancestorsOmitted(): bigint | undefined {
        return this._ancestorsOmitted;
    }
    public get source(): string | undefined {
        return this._source;
    }
    public get type_(): string {
        return this._type;
    }
    public get field(): string {
        return this._field;
    }
    public get text(): string {
        return this._text;
    }
    public get hit(): string {
        return this._hit;
    }
    public get line(): bigint {
        return this._line;
    }
    public get project(): string | undefined {
        return this._project;
    }
    public get task(): string | undefined {
        return this._task;
    }
    public get artifact(): string | undefined {
        return this._artifact;
    }
    public get truncated(): boolean | undefined {
        return this._truncated;
    }
    public get semanticOnly(): boolean | undefined {
        return this._semanticOnly;
    }
    public get page(): bigint | undefined {
        return this._page;
    }
    public get taskId(): string | undefined {
        return this._taskId;
    }
    public get taskTitle(): string | undefined {
        return this._taskTitle;
    }
    public get taskStatus(): string | undefined {
        return this._taskStatus;
    }
    public get taskDisposition(): string | undefined {
        return this._taskDisposition;
    }
    public get taskArchived(): boolean | undefined {
        return this._taskArchived;
    }
    public get taskType(): string | undefined {
        return this._taskType;
    }
    public get sourceId(): bigint | undefined {
        return this._sourceId;
    }
    public get sourceKey(): string | undefined {
        return this._sourceKey;
    }
    public get sourceFamily(): string | undefined {
        return this._sourceFamily;
    }
    public get sourceKind(): string | undefined {
        return this._sourceKind;
    }
    public get sourceLabel(): string | undefined {
        return this._sourceLabel;
    }
    public get snippetTruncatedStart(): boolean | undefined {
        return this._snippetTruncatedStart;
    }
    public get snippetTruncatedEnd(): boolean | undefined {
        return this._snippetTruncatedEnd;
    }
    public get label(): string | undefined {
        return this._label;
    }
    public get location(): string | undefined {
        return this._location;
    }
    public get revision(): string | undefined {
        return this._revision;
    }
    public get digest(): string | undefined {
        return this._digest;
    }
    public get snippet(): string | undefined {
        return this._snippet;
    }
    public get snippetStartByte(): bigint | undefined {
        return this._snippetStartByte;
    }
    public get startByte(): bigint | undefined {
        return this._startByte;
    }
    public get endByte(): bigint | undefined {
        return this._endByte;
    }
    public get score(): number | undefined {
        return this._score;
    }
    public get matchedBy(): Array<string> | undefined {
        return this._matchedBy;
    }
    public get highlights(): Array<Highlight> | undefined {
        return this._highlights;
    }
    public get flowState(): string | undefined {
        return this._flowState;
    }
    public get waitKey(): string | undefined {
        return this._waitKey;
    }

    public toJSON(): Record<string, unknown> {
        return {
            ancestors: this._ancestors !== undefined ? this._ancestors : undefined,
            ancestorsOmitted: this._ancestorsOmitted !== undefined ? this._ancestorsOmitted : undefined,
            source: this._source !== undefined ? this._source : undefined,
            type: this._type,
            field: this._field,
            text: this._text,
            hit: this._hit,
            line: this._line,
            project: this._project !== undefined ? this._project : undefined,
            task: this._task !== undefined ? this._task : undefined,
            artifact: this._artifact !== undefined ? this._artifact : undefined,
            truncated: this._truncated !== undefined ? this._truncated : undefined,
            semanticOnly: this._semanticOnly !== undefined ? this._semanticOnly : undefined,
            page: this._page !== undefined ? this._page : undefined,
            taskId: this._taskId !== undefined ? this._taskId : undefined,
            taskTitle: this._taskTitle !== undefined ? this._taskTitle : undefined,
            taskStatus: this._taskStatus !== undefined ? this._taskStatus : undefined,
            taskDisposition: this._taskDisposition !== undefined ? this._taskDisposition : undefined,
            taskArchived: this._taskArchived !== undefined ? this._taskArchived : undefined,
            taskType: this._taskType !== undefined ? this._taskType : undefined,
            sourceId: this._sourceId !== undefined ? this._sourceId : undefined,
            sourceKey: this._sourceKey !== undefined ? this._sourceKey : undefined,
            sourceFamily: this._sourceFamily !== undefined ? this._sourceFamily : undefined,
            sourceKind: this._sourceKind !== undefined ? this._sourceKind : undefined,
            sourceLabel: this._sourceLabel !== undefined ? this._sourceLabel : undefined,
            snippetTruncatedStart: this._snippetTruncatedStart !== undefined ? this._snippetTruncatedStart : undefined,
            snippetTruncatedEnd: this._snippetTruncatedEnd !== undefined ? this._snippetTruncatedEnd : undefined,
            label: this._label !== undefined ? this._label : undefined,
            location: this._location !== undefined ? this._location : undefined,
            revision: this._revision !== undefined ? this._revision : undefined,
            digest: this._digest !== undefined ? this._digest : undefined,
            snippet: this._snippet !== undefined ? this._snippet : undefined,
            snippetStartByte: this._snippetStartByte !== undefined ? this._snippetStartByte : undefined,
            startByte: this._startByte !== undefined ? this._startByte : undefined,
            endByte: this._endByte !== undefined ? this._endByte : undefined,
            score: this._score !== undefined ? this._score : undefined,
            matchedBy: this._matchedBy !== undefined ? this._matchedBy : undefined,
            highlights: this._highlights !== undefined ? this._highlights : undefined,
            flowState: this._flowState !== undefined ? this._flowState : undefined,
            waitKey: this._waitKey !== undefined ? this._waitKey : undefined
        };
    }

    public with(overrides: {ancestors?: Array<TaskRef> | undefined; ancestorsOmitted?: bigint | undefined; source?: string | undefined; type?: string; field?: string; text?: string; hit?: string; line?: bigint; project?: string | undefined; task?: string | undefined; artifact?: string | undefined; truncated?: boolean | undefined; semanticOnly?: boolean | undefined; page?: bigint | undefined; taskId?: string | undefined; taskTitle?: string | undefined; taskStatus?: string | undefined; taskDisposition?: string | undefined; taskArchived?: boolean | undefined; taskType?: string | undefined; sourceId?: bigint | undefined; sourceKey?: string | undefined; sourceFamily?: string | undefined; sourceKind?: string | undefined; sourceLabel?: string | undefined; snippetTruncatedStart?: boolean | undefined; snippetTruncatedEnd?: boolean | undefined; label?: string | undefined; location?: string | undefined; revision?: string | undefined; digest?: string | undefined; snippet?: string | undefined; snippetStartByte?: bigint | undefined; startByte?: bigint | undefined; endByte?: bigint | undefined; score?: number | undefined; matchedBy?: Array<string> | undefined; highlights?: Array<Highlight> | undefined; flowState?: string | undefined; waitKey?: string | undefined}): SearchHit {
        return new SearchHit(
            'ancestors' in overrides ? overrides.ancestors! : this._ancestors,
            'ancestorsOmitted' in overrides ? overrides.ancestorsOmitted! : this._ancestorsOmitted,
            'source' in overrides ? overrides.source! : this._source,
            'type' in overrides ? overrides.type! : this._type,
            'field' in overrides ? overrides.field! : this._field,
            'text' in overrides ? overrides.text! : this._text,
            'hit' in overrides ? overrides.hit! : this._hit,
            'line' in overrides ? overrides.line! : this._line,
            'project' in overrides ? overrides.project! : this._project,
            'task' in overrides ? overrides.task! : this._task,
            'artifact' in overrides ? overrides.artifact! : this._artifact,
            'truncated' in overrides ? overrides.truncated! : this._truncated,
            'semanticOnly' in overrides ? overrides.semanticOnly! : this._semanticOnly,
            'page' in overrides ? overrides.page! : this._page,
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'taskTitle' in overrides ? overrides.taskTitle! : this._taskTitle,
            'taskStatus' in overrides ? overrides.taskStatus! : this._taskStatus,
            'taskDisposition' in overrides ? overrides.taskDisposition! : this._taskDisposition,
            'taskArchived' in overrides ? overrides.taskArchived! : this._taskArchived,
            'taskType' in overrides ? overrides.taskType! : this._taskType,
            'sourceId' in overrides ? overrides.sourceId! : this._sourceId,
            'sourceKey' in overrides ? overrides.sourceKey! : this._sourceKey,
            'sourceFamily' in overrides ? overrides.sourceFamily! : this._sourceFamily,
            'sourceKind' in overrides ? overrides.sourceKind! : this._sourceKind,
            'sourceLabel' in overrides ? overrides.sourceLabel! : this._sourceLabel,
            'snippetTruncatedStart' in overrides ? overrides.snippetTruncatedStart! : this._snippetTruncatedStart,
            'snippetTruncatedEnd' in overrides ? overrides.snippetTruncatedEnd! : this._snippetTruncatedEnd,
            'label' in overrides ? overrides.label! : this._label,
            'location' in overrides ? overrides.location! : this._location,
            'revision' in overrides ? overrides.revision! : this._revision,
            'digest' in overrides ? overrides.digest! : this._digest,
            'snippet' in overrides ? overrides.snippet! : this._snippet,
            'snippetStartByte' in overrides ? overrides.snippetStartByte! : this._snippetStartByte,
            'startByte' in overrides ? overrides.startByte! : this._startByte,
            'endByte' in overrides ? overrides.endByte! : this._endByte,
            'score' in overrides ? overrides.score! : this._score,
            'matchedBy' in overrides ? overrides.matchedBy! : this._matchedBy,
            'highlights' in overrides ? overrides.highlights! : this._highlights,
            'flowState' in overrides ? overrides.flowState! : this._flowState,
            'waitKey' in overrides ? overrides.waitKey! : this._waitKey
        );
    }

    public static fromPlain(obj: {ancestors: Array<TaskRef> | undefined; ancestorsOmitted: bigint | undefined; source: string | undefined; type: string; field: string; text: string; hit: string; line: bigint; project: string | undefined; task: string | undefined; artifact: string | undefined; truncated: boolean | undefined; semanticOnly: boolean | undefined; page: bigint | undefined; taskId: string | undefined; taskTitle: string | undefined; taskStatus: string | undefined; taskDisposition: string | undefined; taskArchived: boolean | undefined; taskType: string | undefined; sourceId: bigint | undefined; sourceKey: string | undefined; sourceFamily: string | undefined; sourceKind: string | undefined; sourceLabel: string | undefined; snippetTruncatedStart: boolean | undefined; snippetTruncatedEnd: boolean | undefined; label: string | undefined; location: string | undefined; revision: string | undefined; digest: string | undefined; snippet: string | undefined; snippetStartByte: bigint | undefined; startByte: bigint | undefined; endByte: bigint | undefined; score: number | undefined; matchedBy: Array<string> | undefined; highlights: Array<Highlight> | undefined; flowState: string | undefined; waitKey: string | undefined}): SearchHit {
        return new SearchHit(
            obj.ancestors,
            obj.ancestorsOmitted,
            obj.source,
            obj.type,
            obj.field,
            obj.text,
            obj.hit,
            obj.line,
            obj.project,
            obj.task,
            obj.artifact,
            obj.truncated,
            obj.semanticOnly,
            obj.page,
            obj.taskId,
            obj.taskTitle,
            obj.taskStatus,
            obj.taskDisposition,
            obj.taskArchived,
            obj.taskType,
            obj.sourceId,
            obj.sourceKey,
            obj.sourceFamily,
            obj.sourceKind,
            obj.sourceLabel,
            obj.snippetTruncatedStart,
            obj.snippetTruncatedEnd,
            obj.label,
            obj.location,
            obj.revision,
            obj.digest,
            obj.snippet,
            obj.snippetStartByte,
            obj.startByte,
            obj.endByte,
            obj.score,
            obj.matchedBy,
            obj.highlights,
            obj.flowState,
            obj.waitKey
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return SearchHit.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return SearchHit.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#SearchHit'
    public baboonTypeIdentifier() {
        return SearchHit.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return SearchHit.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return SearchHit.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return SearchHit.BaboonMinReaderVersions
    }
    public static jsonCodec(): SearchHit_JsonCodec {
        return SearchHit_JsonCodec.instance
    }
    public static binCodec(): SearchHit_UEBACodec {
        return SearchHit_UEBACodec.instance
    }
}

export class SearchHit_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: SearchHit): unknown {
        if (this !== SearchHit_JsonCodec.lazyInstance.value) {
          return SearchHit_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "ancestors": value.ancestors === undefined ? null : Array.from(value.ancestors).map(item => TaskRef_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "ancestorsOmitted": value.ancestorsOmitted === undefined ? null : value.ancestorsOmitted.toString(),
            "source": value.source === undefined ? null : value.source,
            "type": value.type_,
            "field": value.field,
            "text": value.text,
            "hit": value.hit,
            "line": value.line.toString(),
            "project": value.project === undefined ? null : value.project,
            "task": value.task === undefined ? null : value.task,
            "artifact": value.artifact === undefined ? null : value.artifact,
            "truncated": value.truncated === undefined ? null : value.truncated,
            "semanticOnly": value.semanticOnly === undefined ? null : value.semanticOnly,
            "page": value.page === undefined ? null : value.page.toString(),
            "taskId": value.taskId === undefined ? null : value.taskId,
            "taskTitle": value.taskTitle === undefined ? null : value.taskTitle,
            "taskStatus": value.taskStatus === undefined ? null : value.taskStatus,
            "taskDisposition": value.taskDisposition === undefined ? null : value.taskDisposition,
            "taskArchived": value.taskArchived === undefined ? null : value.taskArchived,
            "taskType": value.taskType === undefined ? null : value.taskType,
            "sourceId": value.sourceId === undefined ? null : value.sourceId.toString(),
            "sourceKey": value.sourceKey === undefined ? null : value.sourceKey,
            "sourceFamily": value.sourceFamily === undefined ? null : value.sourceFamily,
            "sourceKind": value.sourceKind === undefined ? null : value.sourceKind,
            "sourceLabel": value.sourceLabel === undefined ? null : value.sourceLabel,
            "snippetTruncatedStart": value.snippetTruncatedStart === undefined ? null : value.snippetTruncatedStart,
            "snippetTruncatedEnd": value.snippetTruncatedEnd === undefined ? null : value.snippetTruncatedEnd,
            "label": value.label === undefined ? null : value.label,
            "location": value.location === undefined ? null : value.location,
            "revision": value.revision === undefined ? null : value.revision,
            "digest": value.digest === undefined ? null : value.digest,
            "snippet": value.snippet === undefined ? null : value.snippet,
            "snippetStartByte": value.snippetStartByte === undefined ? null : value.snippetStartByte.toString(),
            "startByte": value.startByte === undefined ? null : value.startByte.toString(),
            "endByte": value.endByte === undefined ? null : value.endByte.toString(),
            "score": value.score === undefined ? null : value.score,
            "matchedBy": value.matchedBy === undefined ? null : Array.from(value.matchedBy),
            "highlights": value.highlights === undefined ? null : Array.from(value.highlights).map(item => Highlight_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "flowState": value.flowState === undefined ? null : value.flowState,
            "waitKey": value.waitKey === undefined ? null : value.waitKey,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): SearchHit {
        if (this !== SearchHit_JsonCodec .lazyInstance.value) {
            return SearchHit_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new SearchHit (
            obj["ancestors"] === undefined || obj["ancestors"] === null ? undefined : obj["ancestors"] === undefined || obj["ancestors"] === null ? undefined : (obj["ancestors"] as unknown[]).map(item => TaskRef_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["ancestorsOmitted"] === undefined || obj["ancestorsOmitted"] === null ? undefined : obj["ancestorsOmitted"] === undefined || obj["ancestorsOmitted"] === null ? undefined : BaboonInt64.read(obj["ancestorsOmitted"], "i64/u64"),
            obj["source"] === undefined || obj["source"] === null ? undefined : obj["source"] === undefined || obj["source"] === null ? undefined : obj["source"] as string,
            obj["type"] as string,
            obj["field"] as string,
            obj["text"] as string,
            obj["hit"] as string,
            BaboonInt64.read(obj["line"], "i64/u64"),
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] as string,
            obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] as string,
            obj["truncated"] === undefined || obj["truncated"] === null ? undefined : obj["truncated"] === undefined || obj["truncated"] === null ? undefined : obj["truncated"] as boolean,
            obj["semanticOnly"] === undefined || obj["semanticOnly"] === null ? undefined : obj["semanticOnly"] === undefined || obj["semanticOnly"] === null ? undefined : obj["semanticOnly"] as boolean,
            obj["page"] === undefined || obj["page"] === null ? undefined : obj["page"] === undefined || obj["page"] === null ? undefined : BaboonInt64.read(obj["page"], "i64/u64"),
            obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] as string,
            obj["taskTitle"] === undefined || obj["taskTitle"] === null ? undefined : obj["taskTitle"] === undefined || obj["taskTitle"] === null ? undefined : obj["taskTitle"] as string,
            obj["taskStatus"] === undefined || obj["taskStatus"] === null ? undefined : obj["taskStatus"] === undefined || obj["taskStatus"] === null ? undefined : obj["taskStatus"] as string,
            obj["taskDisposition"] === undefined || obj["taskDisposition"] === null ? undefined : obj["taskDisposition"] === undefined || obj["taskDisposition"] === null ? undefined : obj["taskDisposition"] as string,
            obj["taskArchived"] === undefined || obj["taskArchived"] === null ? undefined : obj["taskArchived"] === undefined || obj["taskArchived"] === null ? undefined : obj["taskArchived"] as boolean,
            obj["taskType"] === undefined || obj["taskType"] === null ? undefined : obj["taskType"] === undefined || obj["taskType"] === null ? undefined : obj["taskType"] as string,
            obj["sourceId"] === undefined || obj["sourceId"] === null ? undefined : obj["sourceId"] === undefined || obj["sourceId"] === null ? undefined : BaboonInt64.read(obj["sourceId"], "i64/u64"),
            obj["sourceKey"] === undefined || obj["sourceKey"] === null ? undefined : obj["sourceKey"] === undefined || obj["sourceKey"] === null ? undefined : obj["sourceKey"] as string,
            obj["sourceFamily"] === undefined || obj["sourceFamily"] === null ? undefined : obj["sourceFamily"] === undefined || obj["sourceFamily"] === null ? undefined : obj["sourceFamily"] as string,
            obj["sourceKind"] === undefined || obj["sourceKind"] === null ? undefined : obj["sourceKind"] === undefined || obj["sourceKind"] === null ? undefined : obj["sourceKind"] as string,
            obj["sourceLabel"] === undefined || obj["sourceLabel"] === null ? undefined : obj["sourceLabel"] === undefined || obj["sourceLabel"] === null ? undefined : obj["sourceLabel"] as string,
            obj["snippetTruncatedStart"] === undefined || obj["snippetTruncatedStart"] === null ? undefined : obj["snippetTruncatedStart"] === undefined || obj["snippetTruncatedStart"] === null ? undefined : obj["snippetTruncatedStart"] as boolean,
            obj["snippetTruncatedEnd"] === undefined || obj["snippetTruncatedEnd"] === null ? undefined : obj["snippetTruncatedEnd"] === undefined || obj["snippetTruncatedEnd"] === null ? undefined : obj["snippetTruncatedEnd"] as boolean,
            obj["label"] === undefined || obj["label"] === null ? undefined : obj["label"] === undefined || obj["label"] === null ? undefined : obj["label"] as string,
            obj["location"] === undefined || obj["location"] === null ? undefined : obj["location"] === undefined || obj["location"] === null ? undefined : obj["location"] as string,
            obj["revision"] === undefined || obj["revision"] === null ? undefined : obj["revision"] === undefined || obj["revision"] === null ? undefined : obj["revision"] as string,
            obj["digest"] === undefined || obj["digest"] === null ? undefined : obj["digest"] === undefined || obj["digest"] === null ? undefined : obj["digest"] as string,
            obj["snippet"] === undefined || obj["snippet"] === null ? undefined : obj["snippet"] === undefined || obj["snippet"] === null ? undefined : obj["snippet"] as string,
            obj["snippetStartByte"] === undefined || obj["snippetStartByte"] === null ? undefined : obj["snippetStartByte"] === undefined || obj["snippetStartByte"] === null ? undefined : BaboonInt64.read(obj["snippetStartByte"], "i64/u64"),
            obj["startByte"] === undefined || obj["startByte"] === null ? undefined : obj["startByte"] === undefined || obj["startByte"] === null ? undefined : BaboonInt64.read(obj["startByte"], "i64/u64"),
            obj["endByte"] === undefined || obj["endByte"] === null ? undefined : obj["endByte"] === undefined || obj["endByte"] === null ? undefined : BaboonInt64.read(obj["endByte"], "i64/u64"),
            obj["score"] === undefined || obj["score"] === null ? undefined : obj["score"] === undefined || obj["score"] === null ? undefined : obj["score"] as number,
            obj["matchedBy"] === undefined || obj["matchedBy"] === null ? undefined : obj["matchedBy"] === undefined || obj["matchedBy"] === null ? undefined : (obj["matchedBy"] as unknown[]).map(item => item as string),
            obj["highlights"] === undefined || obj["highlights"] === null ? undefined : obj["highlights"] === undefined || obj["highlights"] === null ? undefined : (obj["highlights"] as unknown[]).map(item => Highlight_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["flowState"] === undefined || obj["flowState"] === null ? undefined : obj["flowState"] === undefined || obj["flowState"] === null ? undefined : obj["flowState"] as string,
            obj["waitKey"] === undefined || obj["waitKey"] === null ? undefined : obj["waitKey"] === undefined || obj["waitKey"] === null ? undefined : obj["waitKey"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return SearchHit_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return SearchHit_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#SearchHit'
    public baboonTypeIdentifier() {
        return SearchHit_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new SearchHit_JsonCodec())
    public static get instance(): SearchHit_JsonCodec {
        return SearchHit_JsonCodec.lazyInstance.value
    }
}

export class SearchHit_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: SearchHit, writer: BaboonBinWriter): void {
        if (this !== SearchHit_UEBACodec.lazyInstance.value) {
            SearchHit_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.ancestors === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.ancestors).length);
                for (const item of value.ancestors) {
                    TaskRef_UEBACodec.instance.encode(ctx, item, buffer);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.ancestorsOmitted === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.ancestorsOmitted);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.source === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.source);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.type_);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.field);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.text);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.hit);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.line);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.project === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.project);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.task === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.task);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.artifact === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.artifact);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.truncated === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.truncated);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.semanticOnly === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.semanticOnly);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.page === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.page);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.taskId === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.taskId);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.taskTitle === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.taskTitle);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.taskStatus === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.taskStatus);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.taskDisposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.taskDisposition);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.taskArchived === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.taskArchived);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.taskType === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.taskType);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.sourceId === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.sourceId);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.sourceKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.sourceKey);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.sourceFamily === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.sourceFamily);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.sourceKind === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.sourceKind);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.sourceLabel === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.sourceLabel);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.snippetTruncatedStart === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.snippetTruncatedStart);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.snippetTruncatedEnd === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.snippetTruncatedEnd);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.label === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.label);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.location === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.location);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.revision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.revision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.digest === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.digest);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.snippet === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.snippet);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.snippetStartByte === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.snippetStartByte);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.startByte === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.startByte);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.endByte === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.endByte);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.score === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeF64(buffer, value.score);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.matchedBy === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.matchedBy).length);
                for (const item of value.matchedBy) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.highlights === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.highlights).length);
                for (const item of value.highlights) {
                    Highlight_UEBACodec.instance.encode(ctx, item, buffer);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.flowState === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.flowState);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.waitKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.waitKey);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.ancestors === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.ancestors).length);
                for (const item of value.ancestors) {
                    TaskRef_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.ancestorsOmitted === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ancestorsOmitted);
            }
            if (value.source === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.source);
            }
            BinTools.writeString(writer, value.type_);
            BinTools.writeString(writer, value.field);
            BinTools.writeString(writer, value.text);
            BinTools.writeString(writer, value.hit);
            BinTools.writeI64(writer, value.line);
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            if (value.task === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.task);
            }
            if (value.artifact === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.artifact);
            }
            if (value.truncated === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.truncated);
            }
            if (value.semanticOnly === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.semanticOnly);
            }
            if (value.page === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.page);
            }
            if (value.taskId === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskId);
            }
            if (value.taskTitle === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskTitle);
            }
            if (value.taskStatus === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskStatus);
            }
            if (value.taskDisposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskDisposition);
            }
            if (value.taskArchived === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.taskArchived);
            }
            if (value.taskType === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskType);
            }
            if (value.sourceId === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.sourceId);
            }
            if (value.sourceKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.sourceKey);
            }
            if (value.sourceFamily === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.sourceFamily);
            }
            if (value.sourceKind === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.sourceKind);
            }
            if (value.sourceLabel === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.sourceLabel);
            }
            if (value.snippetTruncatedStart === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.snippetTruncatedStart);
            }
            if (value.snippetTruncatedEnd === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.snippetTruncatedEnd);
            }
            if (value.label === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.label);
            }
            if (value.location === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.location);
            }
            if (value.revision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.revision);
            }
            if (value.digest === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.digest);
            }
            if (value.snippet === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.snippet);
            }
            if (value.snippetStartByte === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.snippetStartByte);
            }
            if (value.startByte === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.startByte);
            }
            if (value.endByte === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.endByte);
            }
            if (value.score === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeF64(writer, value.score);
            }
            if (value.matchedBy === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.matchedBy).length);
                for (const item of value.matchedBy) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.highlights === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.highlights).length);
                for (const item of value.highlights) {
                    Highlight_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.flowState === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.flowState);
            }
            if (value.waitKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.waitKey);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): SearchHit {
        if (this !== SearchHit_UEBACodec .lazyInstance.value) {
            return SearchHit_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 39);
        if (ctx.useIndices && indexCount !== 39) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const ancestors = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => TaskRef_UEBACodec.instance.decode(ctx, reader)));
        const ancestorsOmitted = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const source = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const type_ = BinTools.readString(reader);
        const field = BinTools.readString(reader);
        const text = BinTools.readString(reader);
        const hit = BinTools.readString(reader);
        const line = BinTools.readI64(reader);
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const task = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifact = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const truncated = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const semanticOnly = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const page = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const taskId = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskTitle = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskStatus = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskDisposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskArchived = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const taskType = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const sourceId = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const sourceKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const sourceFamily = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const sourceKind = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const sourceLabel = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const snippetTruncatedStart = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const snippetTruncatedEnd = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const label = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const location = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const digest = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const snippet = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const snippetStartByte = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const startByte = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const endByte = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const score = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readF64(reader));
        const matchedBy = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const highlights = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => Highlight_UEBACodec.instance.decode(ctx, reader)));
        const flowState = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const waitKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new SearchHit(
            ancestors,
            ancestorsOmitted,
            source,
            type_,
            field,
            text,
            hit,
            line,
            project,
            task,
            artifact,
            truncated,
            semanticOnly,
            page,
            taskId,
            taskTitle,
            taskStatus,
            taskDisposition,
            taskArchived,
            taskType,
            sourceId,
            sourceKey,
            sourceFamily,
            sourceKind,
            sourceLabel,
            snippetTruncatedStart,
            snippetTruncatedEnd,
            label,
            location,
            revision,
            digest,
            snippet,
            snippetStartByte,
            startByte,
            endByte,
            score,
            matchedBy,
            highlights,
            flowState,
            waitKey,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return SearchHit_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return SearchHit_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#SearchHit'
    public baboonTypeIdentifier() {
        return SearchHit_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new SearchHit_UEBACodec())
    public static get instance(): SearchHit_UEBACodec {
        return SearchHit_UEBACodec.lazyInstance.value
    }
}