import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Failure, Failure_JsonCodec, Failure_UEBACodec} from './Failure'

export class ProjectSummary implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _key: string | undefined;
    private readonly _defaultKey: string | undefined;
    private readonly _lastActivityAt: string | undefined;
    private readonly _error: Failure | undefined;
    private readonly _openTasks: bigint | undefined;
    private readonly _openDecisions: bigint | undefined;
    private readonly _answeredDecisions: bigint | undefined;
    private readonly _allDecisions: bigint | undefined;
    private readonly _blocked: bigint | undefined;
    private readonly _inProgress: bigint | undefined;
    private readonly _needsInput: bigint | undefined;
    private readonly _runningFlows: bigint | undefined;
    private readonly _waitingFlows: bigint | undefined;
    private readonly _attention: bigint | undefined;
    private readonly _states: Record<string, bigint> | undefined;
    private readonly _flowStates: Record<string, bigint> | undefined;

    constructor(project: string, key: string | undefined, defaultKey: string | undefined, lastActivityAt: string | undefined, error: Failure | undefined, openTasks: bigint | undefined, openDecisions: bigint | undefined, answeredDecisions: bigint | undefined, allDecisions: bigint | undefined, blocked: bigint | undefined, inProgress: bigint | undefined, needsInput: bigint | undefined, runningFlows: bigint | undefined, waitingFlows: bigint | undefined, attention: bigint | undefined, states: Record<string, bigint> | undefined, flowStates: Record<string, bigint> | undefined) {
        this._project = project
        this._key = key
        this._defaultKey = defaultKey
        this._lastActivityAt = lastActivityAt
        this._error = error
        this._openTasks = openTasks
        this._openDecisions = openDecisions
        this._answeredDecisions = answeredDecisions
        this._allDecisions = allDecisions
        this._blocked = blocked
        this._inProgress = inProgress
        this._needsInput = needsInput
        this._runningFlows = runningFlows
        this._waitingFlows = waitingFlows
        this._attention = attention
        this._states = states
        this._flowStates = flowStates
    }

    public get project(): string {
        return this._project;
    }
    public get key(): string | undefined {
        return this._key;
    }
    public get defaultKey(): string | undefined {
        return this._defaultKey;
    }
    public get lastActivityAt(): string | undefined {
        return this._lastActivityAt;
    }
    public get error(): Failure | undefined {
        return this._error;
    }
    public get openTasks(): bigint | undefined {
        return this._openTasks;
    }
    public get openDecisions(): bigint | undefined {
        return this._openDecisions;
    }
    public get answeredDecisions(): bigint | undefined {
        return this._answeredDecisions;
    }
    public get allDecisions(): bigint | undefined {
        return this._allDecisions;
    }
    public get blocked(): bigint | undefined {
        return this._blocked;
    }
    public get inProgress(): bigint | undefined {
        return this._inProgress;
    }
    public get needsInput(): bigint | undefined {
        return this._needsInput;
    }
    public get runningFlows(): bigint | undefined {
        return this._runningFlows;
    }
    public get waitingFlows(): bigint | undefined {
        return this._waitingFlows;
    }
    public get attention(): bigint | undefined {
        return this._attention;
    }
    public get states(): Record<string, bigint> | undefined {
        return this._states;
    }
    public get flowStates(): Record<string, bigint> | undefined {
        return this._flowStates;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            key: this._key !== undefined ? this._key : undefined,
            defaultKey: this._defaultKey !== undefined ? this._defaultKey : undefined,
            lastActivityAt: this._lastActivityAt !== undefined ? this._lastActivityAt : undefined,
            error: this._error !== undefined ? this._error : undefined,
            openTasks: this._openTasks !== undefined ? this._openTasks : undefined,
            openDecisions: this._openDecisions !== undefined ? this._openDecisions : undefined,
            answeredDecisions: this._answeredDecisions !== undefined ? this._answeredDecisions : undefined,
            allDecisions: this._allDecisions !== undefined ? this._allDecisions : undefined,
            blocked: this._blocked !== undefined ? this._blocked : undefined,
            inProgress: this._inProgress !== undefined ? this._inProgress : undefined,
            needsInput: this._needsInput !== undefined ? this._needsInput : undefined,
            runningFlows: this._runningFlows !== undefined ? this._runningFlows : undefined,
            waitingFlows: this._waitingFlows !== undefined ? this._waitingFlows : undefined,
            attention: this._attention !== undefined ? this._attention : undefined,
            states: this._states !== undefined ? this._states : undefined,
            flowStates: this._flowStates !== undefined ? this._flowStates : undefined
        };
    }

    public with(overrides: {project?: string; key?: string | undefined; defaultKey?: string | undefined; lastActivityAt?: string | undefined; error?: Failure | undefined; openTasks?: bigint | undefined; openDecisions?: bigint | undefined; answeredDecisions?: bigint | undefined; allDecisions?: bigint | undefined; blocked?: bigint | undefined; inProgress?: bigint | undefined; needsInput?: bigint | undefined; runningFlows?: bigint | undefined; waitingFlows?: bigint | undefined; attention?: bigint | undefined; states?: Record<string, bigint> | undefined; flowStates?: Record<string, bigint> | undefined}): ProjectSummary {
        return new ProjectSummary(
            'project' in overrides ? overrides.project! : this._project,
            'key' in overrides ? overrides.key! : this._key,
            'defaultKey' in overrides ? overrides.defaultKey! : this._defaultKey,
            'lastActivityAt' in overrides ? overrides.lastActivityAt! : this._lastActivityAt,
            'error' in overrides ? overrides.error! : this._error,
            'openTasks' in overrides ? overrides.openTasks! : this._openTasks,
            'openDecisions' in overrides ? overrides.openDecisions! : this._openDecisions,
            'answeredDecisions' in overrides ? overrides.answeredDecisions! : this._answeredDecisions,
            'allDecisions' in overrides ? overrides.allDecisions! : this._allDecisions,
            'blocked' in overrides ? overrides.blocked! : this._blocked,
            'inProgress' in overrides ? overrides.inProgress! : this._inProgress,
            'needsInput' in overrides ? overrides.needsInput! : this._needsInput,
            'runningFlows' in overrides ? overrides.runningFlows! : this._runningFlows,
            'waitingFlows' in overrides ? overrides.waitingFlows! : this._waitingFlows,
            'attention' in overrides ? overrides.attention! : this._attention,
            'states' in overrides ? overrides.states! : this._states,
            'flowStates' in overrides ? overrides.flowStates! : this._flowStates
        );
    }

    public static fromPlain(obj: {project: string; key: string | undefined; defaultKey: string | undefined; lastActivityAt: string | undefined; error: Failure | undefined; openTasks: bigint | undefined; openDecisions: bigint | undefined; answeredDecisions: bigint | undefined; allDecisions: bigint | undefined; blocked: bigint | undefined; inProgress: bigint | undefined; needsInput: bigint | undefined; runningFlows: bigint | undefined; waitingFlows: bigint | undefined; attention: bigint | undefined; states: Record<string, bigint> | undefined; flowStates: Record<string, bigint> | undefined}): ProjectSummary {
        return new ProjectSummary(
            obj.project,
            obj.key,
            obj.defaultKey,
            obj.lastActivityAt,
            obj.error,
            obj.openTasks,
            obj.openDecisions,
            obj.answeredDecisions,
            obj.allDecisions,
            obj.blocked,
            obj.inProgress,
            obj.needsInput,
            obj.runningFlows,
            obj.waitingFlows,
            obj.attention,
            obj.states,
            obj.flowStates
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ProjectSummary.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ProjectSummary.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ProjectSummary'
    public baboonTypeIdentifier() {
        return ProjectSummary.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ProjectSummary.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ProjectSummary.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ProjectSummary.BaboonMinReaderVersions
    }
    public static jsonCodec(): ProjectSummary_JsonCodec {
        return ProjectSummary_JsonCodec.instance
    }
    public static binCodec(): ProjectSummary_UEBACodec {
        return ProjectSummary_UEBACodec.instance
    }
}

export class ProjectSummary_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ProjectSummary): unknown {
        if (this !== ProjectSummary_JsonCodec.lazyInstance.value) {
          return ProjectSummary_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "key": value.key === undefined ? null : value.key,
            "defaultKey": value.defaultKey === undefined ? null : value.defaultKey,
            "lastActivityAt": value.lastActivityAt === undefined ? null : value.lastActivityAt,
            "error": value.error === undefined ? null : Failure_JsonCodec.instance.encode(BaboonCodecContext.Default, value.error),
            "openTasks": value.openTasks === undefined ? null : value.openTasks.toString(),
            "openDecisions": value.openDecisions === undefined ? null : value.openDecisions.toString(),
            "answeredDecisions": value.answeredDecisions === undefined ? null : value.answeredDecisions.toString(),
            "allDecisions": value.allDecisions === undefined ? null : value.allDecisions.toString(),
            "blocked": value.blocked === undefined ? null : value.blocked.toString(),
            "inProgress": value.inProgress === undefined ? null : value.inProgress.toString(),
            "needsInput": value.needsInput === undefined ? null : value.needsInput.toString(),
            "runningFlows": value.runningFlows === undefined ? null : value.runningFlows.toString(),
            "waitingFlows": value.waitingFlows === undefined ? null : value.waitingFlows.toString(),
            "attention": value.attention === undefined ? null : value.attention.toString(),
            "states": value.states === undefined ? null : Object.fromEntries(Object.entries(value.states).map(([k, v]) => [k, v.toString()])),
            "flowStates": value.flowStates === undefined ? null : Object.fromEntries(Object.entries(value.flowStates).map(([k, v]) => [k, v.toString()])),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ProjectSummary {
        if (this !== ProjectSummary_JsonCodec .lazyInstance.value) {
            return ProjectSummary_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ProjectSummary (
            obj["project"] as string,
            obj["key"] === undefined || obj["key"] === null ? undefined : obj["key"] === undefined || obj["key"] === null ? undefined : obj["key"] as string,
            obj["defaultKey"] === undefined || obj["defaultKey"] === null ? undefined : obj["defaultKey"] === undefined || obj["defaultKey"] === null ? undefined : obj["defaultKey"] as string,
            obj["lastActivityAt"] === undefined || obj["lastActivityAt"] === null ? undefined : obj["lastActivityAt"] === undefined || obj["lastActivityAt"] === null ? undefined : obj["lastActivityAt"] as string,
            obj["error"] === undefined || obj["error"] === null ? undefined : obj["error"] === undefined || obj["error"] === null ? undefined : Failure_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["error"]),
            obj["openTasks"] === undefined || obj["openTasks"] === null ? undefined : obj["openTasks"] === undefined || obj["openTasks"] === null ? undefined : BaboonInt64.read(obj["openTasks"], "i64/u64"),
            obj["openDecisions"] === undefined || obj["openDecisions"] === null ? undefined : obj["openDecisions"] === undefined || obj["openDecisions"] === null ? undefined : BaboonInt64.read(obj["openDecisions"], "i64/u64"),
            obj["answeredDecisions"] === undefined || obj["answeredDecisions"] === null ? undefined : obj["answeredDecisions"] === undefined || obj["answeredDecisions"] === null ? undefined : BaboonInt64.read(obj["answeredDecisions"], "i64/u64"),
            obj["allDecisions"] === undefined || obj["allDecisions"] === null ? undefined : obj["allDecisions"] === undefined || obj["allDecisions"] === null ? undefined : BaboonInt64.read(obj["allDecisions"], "i64/u64"),
            obj["blocked"] === undefined || obj["blocked"] === null ? undefined : obj["blocked"] === undefined || obj["blocked"] === null ? undefined : BaboonInt64.read(obj["blocked"], "i64/u64"),
            obj["inProgress"] === undefined || obj["inProgress"] === null ? undefined : obj["inProgress"] === undefined || obj["inProgress"] === null ? undefined : BaboonInt64.read(obj["inProgress"], "i64/u64"),
            obj["needsInput"] === undefined || obj["needsInput"] === null ? undefined : obj["needsInput"] === undefined || obj["needsInput"] === null ? undefined : BaboonInt64.read(obj["needsInput"], "i64/u64"),
            obj["runningFlows"] === undefined || obj["runningFlows"] === null ? undefined : obj["runningFlows"] === undefined || obj["runningFlows"] === null ? undefined : BaboonInt64.read(obj["runningFlows"], "i64/u64"),
            obj["waitingFlows"] === undefined || obj["waitingFlows"] === null ? undefined : obj["waitingFlows"] === undefined || obj["waitingFlows"] === null ? undefined : BaboonInt64.read(obj["waitingFlows"], "i64/u64"),
            obj["attention"] === undefined || obj["attention"] === null ? undefined : obj["attention"] === undefined || obj["attention"] === null ? undefined : BaboonInt64.read(obj["attention"], "i64/u64"),
            obj["states"] === undefined || obj["states"] === null ? undefined : obj["states"] === undefined || obj["states"] === null ? undefined : Object.fromEntries(Object.entries(obj["states"] as Record<string, unknown>).map(([k, v]) => [k, BaboonInt64.read(v, "i64/u64")])),
            obj["flowStates"] === undefined || obj["flowStates"] === null ? undefined : obj["flowStates"] === undefined || obj["flowStates"] === null ? undefined : Object.fromEntries(Object.entries(obj["flowStates"] as Record<string, unknown>).map(([k, v]) => [k, BaboonInt64.read(v, "i64/u64")])),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ProjectSummary_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ProjectSummary_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ProjectSummary'
    public baboonTypeIdentifier() {
        return ProjectSummary_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ProjectSummary_JsonCodec())
    public static get instance(): ProjectSummary_JsonCodec {
        return ProjectSummary_JsonCodec.lazyInstance.value
    }
}

export class ProjectSummary_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ProjectSummary, writer: BaboonBinWriter): void {
        if (this !== ProjectSummary_UEBACodec.lazyInstance.value) {
            ProjectSummary_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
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
                if (value.key === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.key);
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
                if (value.defaultKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.defaultKey);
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
                if (value.lastActivityAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.lastActivityAt);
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
                if (value.error === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Failure_UEBACodec.instance.encode(ctx, value.error, buffer);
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
                if (value.openTasks === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.openTasks);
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
                if (value.openDecisions === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.openDecisions);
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
                if (value.answeredDecisions === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.answeredDecisions);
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
                if (value.allDecisions === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.allDecisions);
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
                if (value.blocked === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.blocked);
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
                if (value.inProgress === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.inProgress);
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
                if (value.needsInput === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.needsInput);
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
                if (value.runningFlows === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.runningFlows);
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
                if (value.waitingFlows === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.waitingFlows);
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
                if (value.attention === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.attention);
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
                if (value.states === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                {
                    const entries = Object.entries(value.states);
                    BinTools.writeI32(buffer, entries.length);
                    for (const [k, v] of entries) {
                        BinTools.writeString(buffer, k);
                        BinTools.writeI64(buffer, v);
                    }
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
                if (value.flowStates === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                {
                    const entries = Object.entries(value.flowStates);
                    BinTools.writeI32(buffer, entries.length);
                    for (const [k, v] of entries) {
                        BinTools.writeString(buffer, k);
                        BinTools.writeI64(buffer, v);
                    }
                }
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
            BinTools.writeString(writer, value.project);
            if (value.key === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.key);
            }
            if (value.defaultKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.defaultKey);
            }
            if (value.lastActivityAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.lastActivityAt);
            }
            if (value.error === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Failure_UEBACodec.instance.encode(ctx, value.error, writer);
            }
            if (value.openTasks === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.openTasks);
            }
            if (value.openDecisions === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.openDecisions);
            }
            if (value.answeredDecisions === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.answeredDecisions);
            }
            if (value.allDecisions === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.allDecisions);
            }
            if (value.blocked === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.blocked);
            }
            if (value.inProgress === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.inProgress);
            }
            if (value.needsInput === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.needsInput);
            }
            if (value.runningFlows === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.runningFlows);
            }
            if (value.waitingFlows === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.waitingFlows);
            }
            if (value.attention === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.attention);
            }
            if (value.states === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                {
                    const entries = Object.entries(value.states);
                    BinTools.writeI32(writer, entries.length);
                    for (const [k, v] of entries) {
                        BinTools.writeString(writer, k);
                        BinTools.writeI64(writer, v);
                    }
                }
            }
            if (value.flowStates === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                {
                    const entries = Object.entries(value.flowStates);
                    BinTools.writeI32(writer, entries.length);
                    for (const [k, v] of entries) {
                        BinTools.writeString(writer, k);
                        BinTools.writeI64(writer, v);
                    }
                }
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ProjectSummary {
        if (this !== ProjectSummary_UEBACodec .lazyInstance.value) {
            return ProjectSummary_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 17);
        if (ctx.useIndices && indexCount !== 17) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const key = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const defaultKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const lastActivityAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const error = (BinTools.readByte(reader) === 0 ? undefined : Failure_UEBACodec.instance.decode(ctx, reader));
        const openTasks = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const openDecisions = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const answeredDecisions = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const allDecisions = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const blocked = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const inProgress = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const needsInput = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const runningFlows = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const waitingFlows = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const attention = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const states = (BinTools.readByte(reader) === 0 ? undefined : Object.fromEntries(Array.from({ length: BinTools.readI32(reader) }, () => [BinTools.readString(reader), BinTools.readI64(reader)] as const)));
        const flowStates = (BinTools.readByte(reader) === 0 ? undefined : Object.fromEntries(Array.from({ length: BinTools.readI32(reader) }, () => [BinTools.readString(reader), BinTools.readI64(reader)] as const)));
        return new ProjectSummary(
            project,
            key,
            defaultKey,
            lastActivityAt,
            error,
            openTasks,
            openDecisions,
            answeredDecisions,
            allDecisions,
            blocked,
            inProgress,
            needsInput,
            runningFlows,
            waitingFlows,
            attention,
            states,
            flowStates,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ProjectSummary_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ProjectSummary_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ProjectSummary'
    public baboonTypeIdentifier() {
        return ProjectSummary_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ProjectSummary_UEBACodec())
    public static get instance(): ProjectSummary_UEBACodec {
        return ProjectSummary_UEBACodec.lazyInstance.value
    }
}