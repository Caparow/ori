import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'

export class In implements BaboonGeneratedLatest {
    private readonly _activeOnly: boolean | undefined;
    private readonly _agent: Array<string> | undefined;
    private readonly _all: boolean | undefined;
    private readonly _archived: boolean | undefined;
    private readonly _artifact: Array<string> | undefined;
    private readonly _assignee: Array<string> | undefined;
    private readonly _blocking: boolean | undefined;
    private readonly _context: bigint | undefined;
    private readonly _cursor: string | undefined;
    private readonly _decisionState: Array<string> | undefined;
    private readonly _field: Array<string> | undefined;
    private readonly _findingStatus: Array<string> | undefined;
    private readonly _flowState: Array<string> | undefined;
    private readonly _history: boolean | undefined;
    private readonly _limit: bigint | undefined;
    private readonly _mode: string | undefined;
    private readonly _ownerOnly: boolean | undefined;
    private readonly _project: string | undefined;
    private readonly _session: Array<string> | undefined;
    private readonly _severity: Array<string> | undefined;
    private readonly _since: string | undefined;
    private readonly _sourceKind: Array<string> | undefined;
    private readonly _status: Array<string> | undefined;
    private readonly _storage: Array<string> | undefined;
    private readonly _tag: Array<string> | undefined;
    private readonly _task: string | undefined;
    private readonly _text: string;
    private readonly _type: Array<string> | undefined;
    private readonly _until: string | undefined;
    private readonly _verbose: boolean | undefined;

    constructor(activeOnly: boolean | undefined, agent: Array<string> | undefined, all: boolean | undefined, archived: boolean | undefined, artifact: Array<string> | undefined, assignee: Array<string> | undefined, blocking: boolean | undefined, context: bigint | undefined, cursor: string | undefined, decisionState: Array<string> | undefined, field: Array<string> | undefined, findingStatus: Array<string> | undefined, flowState: Array<string> | undefined, history: boolean | undefined, limit: bigint | undefined, mode: string | undefined, ownerOnly: boolean | undefined, project: string | undefined, session: Array<string> | undefined, severity: Array<string> | undefined, since: string | undefined, sourceKind: Array<string> | undefined, status: Array<string> | undefined, storage: Array<string> | undefined, tag: Array<string> | undefined, task: string | undefined, text: string, type_: Array<string> | undefined, until: string | undefined, verbose: boolean | undefined) {
        this._activeOnly = activeOnly
        this._agent = agent
        this._all = all
        this._archived = archived
        this._artifact = artifact
        this._assignee = assignee
        this._blocking = blocking
        this._context = context
        this._cursor = cursor
        this._decisionState = decisionState
        this._field = field
        this._findingStatus = findingStatus
        this._flowState = flowState
        this._history = history
        this._limit = limit
        this._mode = mode
        this._ownerOnly = ownerOnly
        this._project = project
        this._session = session
        this._severity = severity
        this._since = since
        this._sourceKind = sourceKind
        this._status = status
        this._storage = storage
        this._tag = tag
        this._task = task
        this._text = text
        this._type = type_
        this._until = until
        this._verbose = verbose
    }

    public get activeOnly(): boolean | undefined {
        return this._activeOnly;
    }
    public get agent(): Array<string> | undefined {
        return this._agent;
    }
    public get all(): boolean | undefined {
        return this._all;
    }
    public get archived(): boolean | undefined {
        return this._archived;
    }
    public get artifact(): Array<string> | undefined {
        return this._artifact;
    }
    public get assignee(): Array<string> | undefined {
        return this._assignee;
    }
    public get blocking(): boolean | undefined {
        return this._blocking;
    }
    public get context(): bigint | undefined {
        return this._context;
    }
    public get cursor(): string | undefined {
        return this._cursor;
    }
    public get decisionState(): Array<string> | undefined {
        return this._decisionState;
    }
    public get field(): Array<string> | undefined {
        return this._field;
    }
    public get findingStatus(): Array<string> | undefined {
        return this._findingStatus;
    }
    public get flowState(): Array<string> | undefined {
        return this._flowState;
    }
    public get history(): boolean | undefined {
        return this._history;
    }
    public get limit(): bigint | undefined {
        return this._limit;
    }
    public get mode(): string | undefined {
        return this._mode;
    }
    public get ownerOnly(): boolean | undefined {
        return this._ownerOnly;
    }
    public get project(): string | undefined {
        return this._project;
    }
    public get session(): Array<string> | undefined {
        return this._session;
    }
    public get severity(): Array<string> | undefined {
        return this._severity;
    }
    public get since(): string | undefined {
        return this._since;
    }
    public get sourceKind(): Array<string> | undefined {
        return this._sourceKind;
    }
    public get status(): Array<string> | undefined {
        return this._status;
    }
    public get storage(): Array<string> | undefined {
        return this._storage;
    }
    public get tag(): Array<string> | undefined {
        return this._tag;
    }
    public get task(): string | undefined {
        return this._task;
    }
    public get text(): string {
        return this._text;
    }
    public get type_(): Array<string> | undefined {
        return this._type;
    }
    public get until(): string | undefined {
        return this._until;
    }
    public get verbose(): boolean | undefined {
        return this._verbose;
    }

    public toJSON(): Record<string, unknown> {
        return {
            activeOnly: this._activeOnly !== undefined ? this._activeOnly : undefined,
            agent: this._agent !== undefined ? this._agent : undefined,
            all: this._all !== undefined ? this._all : undefined,
            archived: this._archived !== undefined ? this._archived : undefined,
            artifact: this._artifact !== undefined ? this._artifact : undefined,
            assignee: this._assignee !== undefined ? this._assignee : undefined,
            blocking: this._blocking !== undefined ? this._blocking : undefined,
            context: this._context !== undefined ? this._context : undefined,
            cursor: this._cursor !== undefined ? this._cursor : undefined,
            decisionState: this._decisionState !== undefined ? this._decisionState : undefined,
            field: this._field !== undefined ? this._field : undefined,
            findingStatus: this._findingStatus !== undefined ? this._findingStatus : undefined,
            flowState: this._flowState !== undefined ? this._flowState : undefined,
            history: this._history !== undefined ? this._history : undefined,
            limit: this._limit !== undefined ? this._limit : undefined,
            mode: this._mode !== undefined ? this._mode : undefined,
            ownerOnly: this._ownerOnly !== undefined ? this._ownerOnly : undefined,
            project: this._project !== undefined ? this._project : undefined,
            session: this._session !== undefined ? this._session : undefined,
            severity: this._severity !== undefined ? this._severity : undefined,
            since: this._since !== undefined ? this._since : undefined,
            sourceKind: this._sourceKind !== undefined ? this._sourceKind : undefined,
            status: this._status !== undefined ? this._status : undefined,
            storage: this._storage !== undefined ? this._storage : undefined,
            tag: this._tag !== undefined ? this._tag : undefined,
            task: this._task !== undefined ? this._task : undefined,
            text: this._text,
            type: this._type !== undefined ? this._type : undefined,
            until: this._until !== undefined ? this._until : undefined,
            verbose: this._verbose !== undefined ? this._verbose : undefined
        };
    }

    public with(overrides: {activeOnly?: boolean | undefined; agent?: Array<string> | undefined; all?: boolean | undefined; archived?: boolean | undefined; artifact?: Array<string> | undefined; assignee?: Array<string> | undefined; blocking?: boolean | undefined; context?: bigint | undefined; cursor?: string | undefined; decisionState?: Array<string> | undefined; field?: Array<string> | undefined; findingStatus?: Array<string> | undefined; flowState?: Array<string> | undefined; history?: boolean | undefined; limit?: bigint | undefined; mode?: string | undefined; ownerOnly?: boolean | undefined; project?: string | undefined; session?: Array<string> | undefined; severity?: Array<string> | undefined; since?: string | undefined; sourceKind?: Array<string> | undefined; status?: Array<string> | undefined; storage?: Array<string> | undefined; tag?: Array<string> | undefined; task?: string | undefined; text?: string; type?: Array<string> | undefined; until?: string | undefined; verbose?: boolean | undefined}): In {
        return new In(
            'activeOnly' in overrides ? overrides.activeOnly! : this._activeOnly,
            'agent' in overrides ? overrides.agent! : this._agent,
            'all' in overrides ? overrides.all! : this._all,
            'archived' in overrides ? overrides.archived! : this._archived,
            'artifact' in overrides ? overrides.artifact! : this._artifact,
            'assignee' in overrides ? overrides.assignee! : this._assignee,
            'blocking' in overrides ? overrides.blocking! : this._blocking,
            'context' in overrides ? overrides.context! : this._context,
            'cursor' in overrides ? overrides.cursor! : this._cursor,
            'decisionState' in overrides ? overrides.decisionState! : this._decisionState,
            'field' in overrides ? overrides.field! : this._field,
            'findingStatus' in overrides ? overrides.findingStatus! : this._findingStatus,
            'flowState' in overrides ? overrides.flowState! : this._flowState,
            'history' in overrides ? overrides.history! : this._history,
            'limit' in overrides ? overrides.limit! : this._limit,
            'mode' in overrides ? overrides.mode! : this._mode,
            'ownerOnly' in overrides ? overrides.ownerOnly! : this._ownerOnly,
            'project' in overrides ? overrides.project! : this._project,
            'session' in overrides ? overrides.session! : this._session,
            'severity' in overrides ? overrides.severity! : this._severity,
            'since' in overrides ? overrides.since! : this._since,
            'sourceKind' in overrides ? overrides.sourceKind! : this._sourceKind,
            'status' in overrides ? overrides.status! : this._status,
            'storage' in overrides ? overrides.storage! : this._storage,
            'tag' in overrides ? overrides.tag! : this._tag,
            'task' in overrides ? overrides.task! : this._task,
            'text' in overrides ? overrides.text! : this._text,
            'type' in overrides ? overrides.type! : this._type,
            'until' in overrides ? overrides.until! : this._until,
            'verbose' in overrides ? overrides.verbose! : this._verbose
        );
    }

    public static fromPlain(obj: {activeOnly: boolean | undefined; agent: Array<string> | undefined; all: boolean | undefined; archived: boolean | undefined; artifact: Array<string> | undefined; assignee: Array<string> | undefined; blocking: boolean | undefined; context: bigint | undefined; cursor: string | undefined; decisionState: Array<string> | undefined; field: Array<string> | undefined; findingStatus: Array<string> | undefined; flowState: Array<string> | undefined; history: boolean | undefined; limit: bigint | undefined; mode: string | undefined; ownerOnly: boolean | undefined; project: string | undefined; session: Array<string> | undefined; severity: Array<string> | undefined; since: string | undefined; sourceKind: Array<string> | undefined; status: Array<string> | undefined; storage: Array<string> | undefined; tag: Array<string> | undefined; task: string | undefined; text: string; type: Array<string> | undefined; until: string | undefined; verbose: boolean | undefined}): In {
        return new In(
            obj.activeOnly,
            obj.agent,
            obj.all,
            obj.archived,
            obj.artifact,
            obj.assignee,
            obj.blocking,
            obj.context,
            obj.cursor,
            obj.decisionState,
            obj.field,
            obj.findingStatus,
            obj.flowState,
            obj.history,
            obj.limit,
            obj.mode,
            obj.ownerOnly,
            obj.project,
            obj.session,
            obj.severity,
            obj.since,
            obj.sourceKind,
            obj.status,
            obj.storage,
            obj.tag,
            obj.task,
            obj.text,
            obj.type,
            obj.until,
            obj.verbose
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/SearchService/searchQuery#in'
    public baboonTypeIdentifier() {
        return In.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return In.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return In.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return In.BaboonMinReaderVersions
    }
    public static jsonCodec(): In_JsonCodec {
        return In_JsonCodec.instance
    }
    public static binCodec(): In_UEBACodec {
        return In_UEBACodec.instance
    }
}

export class In_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: In): unknown {
        if (this !== In_JsonCodec.lazyInstance.value) {
          return In_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "activeOnly": value.activeOnly === undefined ? null : value.activeOnly,
            "agent": value.agent === undefined ? null : Array.from(value.agent),
            "all": value.all === undefined ? null : value.all,
            "archived": value.archived === undefined ? null : value.archived,
            "artifact": value.artifact === undefined ? null : Array.from(value.artifact),
            "assignee": value.assignee === undefined ? null : Array.from(value.assignee),
            "blocking": value.blocking === undefined ? null : value.blocking,
            "context": value.context === undefined ? null : value.context.toString(),
            "cursor": value.cursor === undefined ? null : value.cursor,
            "decisionState": value.decisionState === undefined ? null : Array.from(value.decisionState),
            "field": value.field === undefined ? null : Array.from(value.field),
            "findingStatus": value.findingStatus === undefined ? null : Array.from(value.findingStatus),
            "flowState": value.flowState === undefined ? null : Array.from(value.flowState),
            "history": value.history === undefined ? null : value.history,
            "limit": value.limit === undefined ? null : value.limit.toString(),
            "mode": value.mode === undefined ? null : value.mode,
            "ownerOnly": value.ownerOnly === undefined ? null : value.ownerOnly,
            "project": value.project === undefined ? null : value.project,
            "session": value.session === undefined ? null : Array.from(value.session),
            "severity": value.severity === undefined ? null : Array.from(value.severity),
            "since": value.since === undefined ? null : value.since,
            "sourceKind": value.sourceKind === undefined ? null : Array.from(value.sourceKind),
            "status": value.status === undefined ? null : Array.from(value.status),
            "storage": value.storage === undefined ? null : Array.from(value.storage),
            "tag": value.tag === undefined ? null : Array.from(value.tag),
            "task": value.task === undefined ? null : value.task,
            "text": value.text,
            "type": value.type_ === undefined ? null : Array.from(value.type_),
            "until": value.until === undefined ? null : value.until,
            "verbose": value.verbose === undefined ? null : value.verbose,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            obj["activeOnly"] === undefined || obj["activeOnly"] === null ? undefined : obj["activeOnly"] === undefined || obj["activeOnly"] === null ? undefined : obj["activeOnly"] as boolean,
            obj["agent"] === undefined || obj["agent"] === null ? undefined : obj["agent"] === undefined || obj["agent"] === null ? undefined : (obj["agent"] as unknown[]).map(item => item as string),
            obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] as boolean,
            obj["archived"] === undefined || obj["archived"] === null ? undefined : obj["archived"] === undefined || obj["archived"] === null ? undefined : obj["archived"] as boolean,
            obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] === undefined || obj["artifact"] === null ? undefined : (obj["artifact"] as unknown[]).map(item => item as string),
            obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] === undefined || obj["assignee"] === null ? undefined : (obj["assignee"] as unknown[]).map(item => item as string),
            obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] as boolean,
            obj["context"] === undefined || obj["context"] === null ? undefined : obj["context"] === undefined || obj["context"] === null ? undefined : BaboonInt64.read(obj["context"], "i64/u64"),
            obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] as string,
            obj["decisionState"] === undefined || obj["decisionState"] === null ? undefined : obj["decisionState"] === undefined || obj["decisionState"] === null ? undefined : (obj["decisionState"] as unknown[]).map(item => item as string),
            obj["field"] === undefined || obj["field"] === null ? undefined : obj["field"] === undefined || obj["field"] === null ? undefined : (obj["field"] as unknown[]).map(item => item as string),
            obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : (obj["findingStatus"] as unknown[]).map(item => item as string),
            obj["flowState"] === undefined || obj["flowState"] === null ? undefined : obj["flowState"] === undefined || obj["flowState"] === null ? undefined : (obj["flowState"] as unknown[]).map(item => item as string),
            obj["history"] === undefined || obj["history"] === null ? undefined : obj["history"] === undefined || obj["history"] === null ? undefined : obj["history"] as boolean,
            obj["limit"] === undefined || obj["limit"] === null ? undefined : obj["limit"] === undefined || obj["limit"] === null ? undefined : BaboonInt64.read(obj["limit"], "i64/u64"),
            obj["mode"] === undefined || obj["mode"] === null ? undefined : obj["mode"] === undefined || obj["mode"] === null ? undefined : obj["mode"] as string,
            obj["ownerOnly"] === undefined || obj["ownerOnly"] === null ? undefined : obj["ownerOnly"] === undefined || obj["ownerOnly"] === null ? undefined : obj["ownerOnly"] as boolean,
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["session"] === undefined || obj["session"] === null ? undefined : obj["session"] === undefined || obj["session"] === null ? undefined : (obj["session"] as unknown[]).map(item => item as string),
            obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] === undefined || obj["severity"] === null ? undefined : (obj["severity"] as unknown[]).map(item => item as string),
            obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] as string,
            obj["sourceKind"] === undefined || obj["sourceKind"] === null ? undefined : obj["sourceKind"] === undefined || obj["sourceKind"] === null ? undefined : (obj["sourceKind"] as unknown[]).map(item => item as string),
            obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] === undefined || obj["status"] === null ? undefined : (obj["status"] as unknown[]).map(item => item as string),
            obj["storage"] === undefined || obj["storage"] === null ? undefined : obj["storage"] === undefined || obj["storage"] === null ? undefined : (obj["storage"] as unknown[]).map(item => item as string),
            obj["tag"] === undefined || obj["tag"] === null ? undefined : obj["tag"] === undefined || obj["tag"] === null ? undefined : (obj["tag"] as unknown[]).map(item => item as string),
            obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] as string,
            obj["text"] as string,
            obj["type"] === undefined || obj["type"] === null ? undefined : obj["type"] === undefined || obj["type"] === null ? undefined : (obj["type"] as unknown[]).map(item => item as string),
            obj["until"] === undefined || obj["until"] === null ? undefined : obj["until"] === undefined || obj["until"] === null ? undefined : obj["until"] as string,
            obj["verbose"] === undefined || obj["verbose"] === null ? undefined : obj["verbose"] === undefined || obj["verbose"] === null ? undefined : obj["verbose"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/SearchService/searchQuery#in'
    public baboonTypeIdentifier() {
        return In_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_JsonCodec())
    public static get instance(): In_JsonCodec {
        return In_JsonCodec.lazyInstance.value
    }
}

export class In_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void {
        if (this !== In_UEBACodec.lazyInstance.value) {
            In_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.activeOnly === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.activeOnly);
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
                if (value.agent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.agent).length);
                for (const item of value.agent) {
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
                if (value.all === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.all);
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
                if (value.archived === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.archived);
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
                if (value.artifact === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.artifact).length);
                for (const item of value.artifact) {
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
                if (value.assignee === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.assignee).length);
                for (const item of value.assignee) {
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
                if (value.blocking === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.blocking);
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
                if (value.context === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.context);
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
                if (value.cursor === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.cursor);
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
                if (value.decisionState === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.decisionState).length);
                for (const item of value.decisionState) {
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
                if (value.field === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.field).length);
                for (const item of value.field) {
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
                if (value.findingStatus === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.findingStatus).length);
                for (const item of value.findingStatus) {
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
                if (value.flowState === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.flowState).length);
                for (const item of value.flowState) {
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
                if (value.history === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.history);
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
                if (value.limit === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.limit);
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
                if (value.mode === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.mode);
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
                if (value.ownerOnly === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.ownerOnly);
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
                if (value.session === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.session).length);
                for (const item of value.session) {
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
                if (value.severity === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.severity).length);
                for (const item of value.severity) {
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
                if (value.since === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.since);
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
                BinTools.writeI32(buffer, Array.from(value.sourceKind).length);
                for (const item of value.sourceKind) {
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
                if (value.status === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.status).length);
                for (const item of value.status) {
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
                if (value.storage === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.storage).length);
                for (const item of value.storage) {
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
                if (value.tag === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.tag).length);
                for (const item of value.tag) {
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
                if (value.type_ === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.type_).length);
                for (const item of value.type_) {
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
                if (value.until === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.until);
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
                if (value.verbose === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.verbose);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.activeOnly === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.activeOnly);
            }
            if (value.agent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.agent).length);
                for (const item of value.agent) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.all === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.all);
            }
            if (value.archived === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.archived);
            }
            if (value.artifact === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.artifact).length);
                for (const item of value.artifact) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.assignee === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.assignee).length);
                for (const item of value.assignee) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.blocking === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.blocking);
            }
            if (value.context === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.context);
            }
            if (value.cursor === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.cursor);
            }
            if (value.decisionState === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.decisionState).length);
                for (const item of value.decisionState) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.field === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.field).length);
                for (const item of value.field) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.findingStatus === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.findingStatus).length);
                for (const item of value.findingStatus) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.flowState === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.flowState).length);
                for (const item of value.flowState) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.history === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.history);
            }
            if (value.limit === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.limit);
            }
            if (value.mode === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.mode);
            }
            if (value.ownerOnly === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.ownerOnly);
            }
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            if (value.session === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.session).length);
                for (const item of value.session) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.severity === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.severity).length);
                for (const item of value.severity) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.since === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.since);
            }
            if (value.sourceKind === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.sourceKind).length);
                for (const item of value.sourceKind) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.status === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.status).length);
                for (const item of value.status) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.storage === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.storage).length);
                for (const item of value.storage) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.tag === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.tag).length);
                for (const item of value.tag) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.task === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.task);
            }
            BinTools.writeString(writer, value.text);
            if (value.type_ === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.type_).length);
                for (const item of value.type_) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.until === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.until);
            }
            if (value.verbose === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.verbose);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 30);
        if (ctx.useIndices && indexCount !== 30) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const activeOnly = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const agent = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const all = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const archived = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const artifact = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const assignee = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const blocking = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const context = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const cursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const decisionState = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const field = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const findingStatus = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const flowState = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const history = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const limit = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const mode = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const ownerOnly = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const session = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const severity = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const since = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const sourceKind = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const status = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const storage = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const tag = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const task = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const text = BinTools.readString(reader);
        const type_ = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const until = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const verbose = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        return new In(
            activeOnly,
            agent,
            all,
            archived,
            artifact,
            assignee,
            blocking,
            context,
            cursor,
            decisionState,
            field,
            findingStatus,
            flowState,
            history,
            limit,
            mode,
            ownerOnly,
            project,
            session,
            severity,
            since,
            sourceKind,
            status,
            storage,
            tag,
            task,
            text,
            type_,
            until,
            verbose,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/SearchService/searchQuery#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}